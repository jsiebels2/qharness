# qHarness
Testing suite for quantum circuits written in Rust.

## Crates
### ToDo

 `qh-ir`    - Circuit IR (gates, circuits, measurements). Everything else depends on it. (1)

 `qh-exec`  - Jobs, backend selection, seeding, and result caching. (5)

 `qh-noise` - Kraus channels and noise models, including ones built from device calibration. (3)

 `qh-py`    - PyO3 bindings exposed to Python. (concurrent with each new addition)

 `qh-sim`   - The Backend trait and simulators (density matrix now, statevector + trajectories later). (4)

 `qh-tests` - Static checks, statistical assertions, shot estimation, noise threshold search, and reporting. (2)

 `qh-device`- Device models with native gate set, coupling map, and calibration data. (6)

### Done