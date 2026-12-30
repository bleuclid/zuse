//! Measure a direct child before reaping it, preserving its stdout.
use super::*;
use std::{io, os::unix::process::CommandExt, process::Command};
pub fn run(args: &[String]) -> Result<()> {
    let [limit, exe, rest @ ..] = args else {
        return Err("counters TIMEOUT PROGRAM [ARGS...]".into());
    };
    let secs = limit.parse::<u32>()?;
    if secs == 0 {
        return Err("timeout must be positive".into());
    }
    let mut cmd = Command::new(exe);
    cmd.args(rest);
    // SAFETY: alarm is async-signal-safe and the closure captures only an integer.
    unsafe {
        cmd.pre_exec(move || {
            libc::alarm(secs);
            Ok(())
        });
    }
    let mut child = cmd.spawn()?;
    let pid = child.id() as libc::pid_t;
    // SAFETY: Darwin POD output buffers are initialized to zero. The V4 selector
    // corresponds to exactly rusage_info_v4. waitid leaves the child waitable.
    let (mut info, mut usage, mut stats): (libc::siginfo_t, libc::rusage_info_v4, libc::rusage) =
        unsafe { std::mem::zeroed() };
    loop {
        if unsafe {
            libc::waitid(
                libc::P_PID,
                pid as _,
                &mut info,
                libc::WEXITED | libc::WNOWAIT,
            )
        } == 0
        {
            break;
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            let _ = child.wait();
            return Err(error.into());
        }
    }
    let rc = unsafe {
        libc::proc_pid_rusage(
            pid,
            libc::RUSAGE_INFO_V4,
            std::ptr::addr_of_mut!(usage).cast(),
        )
    };
    let mut status = 0;
    loop {
        // SAFETY: this is the same child and both output pointers are valid.
        if unsafe { libc::wait4(pid, &mut status, 0, &mut stats) } == pid {
            break;
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error.into());
        }
    }
    if status != 0 || rc != 0 {
        return Err("child failed or counters unavailable".into());
    }
    eprintln!(
        "\nMETRICS {} {} {} {} {} {}",
        usage.ri_instructions,
        usage.ri_cycles,
        stats.ru_maxrss,
        stats.ru_minflt,
        stats.ru_nvcsw,
        stats.ru_nivcsw
    );
    Ok(())
}
