Plan: add Java Measured, Warning, Uncertain records and new ErrorKind values (INVALID_STD_DEV, UNAVAILABLE_OUTPUT) in java/.
Add one propagate path (darcyFrictionFactor with Measured) over rm_fluidnetwork_*_propagate; plain API untouched.
Tests: Java MeasuredTest called from CoverageTest (gate list unchanged). pytest-bdd does not apply to this project.
