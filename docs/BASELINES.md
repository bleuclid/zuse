# Benchmark evidence

## Zuse Engine and plain prompting

The [README graph](../README.md#zuse-vs-plain-prompting) follows **61 applications** with valid builds in all ten rounds. The graph compares each method with the original build. The 29.8% advantage comes from a separate set of paired timings on held-out inputs for those same 61 applications.

The [full study](benchmarks/zuse-engine/) also reports 63 final comparisons. Two applications had valid finalists but lacked intermediate builds. They appear only in the larger sample. All results measure program execution time, including startup. Agent time and compilation time are excluded.

## Choosing an optimization

The [Crate Map](ROUTER.md) records the workload, baseline and limitations for each candidate. The engine uses [two sets](benchmarks/phase-three/results.csv) of [matched runs](benchmarks/phase-three/repeat/results.csv) to rank candidates for 92 input profiles. The [routing study](benchmarks/routing/) checks when to keep the control.

Component results describe particular machines and workloads. Some entries summarize earlier trials whose raw logs are archived separately. Treat them as leads. Measure the original application, check outputs and confirm improvements on another input. See [known regressions](COVERAGE.md) and [verification commands](VERIFY.md).
