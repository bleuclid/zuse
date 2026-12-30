# Benchmark evidence

## Zuse Engine and plain prompting

The [study](benchmarks/zuse-engine/) includes the paired timings behind the [README graph](../README.md), the per-task results and the calculation method. The curve follows 61 tasks with valid builds in every round. The final comparison uses 63 tasks on held-out inputs. Compare speed ratios with the same baseline and input set.

## Choosing an optimization

The [Crate Map](ROUTER.md) records the workload, baseline and limitations for each candidate. The engine uses [two sets](benchmarks/phase-three/results.csv) of [matched runs](benchmarks/phase-three/repeat/results.csv) to rank candidates for 92 input profiles. The [routing study](benchmarks/routing/) checks when to keep the control.

Component results describe particular machines and workloads. Some entries summarize earlier trials whose raw logs are archived separately. Treat them as leads. Measure the original application, check outputs and confirm improvements on another input. See [known regressions](COVERAGE.md) and [verification commands](VERIFY.md).
