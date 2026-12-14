Implement the Ada crate foundation and all Ada gate steps within the assigned scope.
Read the project plan and API before writing tests, then implement matching errors and public types.
Keep generated fixtures unchanged and direct all Ada build products to target/ada.
Run focused validation and the declared project gate; report unavailable tools explicitly.
Tests first: AUnit compilation failed on the missing Ada packages as expected; added crate, error values, generic types and build projects.
Focused compile found strict style issues and SPARK rejected anonymous access fields; formatter applied and error text now uses a named constant access type.
