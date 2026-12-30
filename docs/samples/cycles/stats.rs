pub fn highest(v: &mut [u32]) -> u32 {
    v.sort_unstable();
    v[v.len() - 1]
}

pub fn middle(v: &mut [u32]) -> u32 {
    v.sort_unstable();
    v[v.len() / 2]
}
