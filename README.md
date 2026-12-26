# Container-Loading

# Profiling
```
cargo build --profile profiling
samply record ./target/profiling/Container-Loading
```

If fails:
```echo '1' | sudo tee /proc/sys/kernel/perf_event_paranoid```