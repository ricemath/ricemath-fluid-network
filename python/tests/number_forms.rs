//! Python forms are generated from the manifest and preserve the existing plain calls.

use std::process::Command;

#[test]
fn assistant_catalog_groups_number_forms_without_hiding_plain_functions() {
    // Given numeric aliases, when cataloged, then only aliases with a plain base are grouped.
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import runpy
from types import ModuleType

public = runpy.run_path('tools/check_assistant.py')['public']
package = ModuleType('number_forms_catalog')
def function():
    pass
package.reynolds = function
package.reynolds_f32 = function
package.reynolds_ratio = function
package.reynolds_i64 = function
package.unlisted = function
package.standalone_ratio = function
assert set(public(package)) == {'reynolds', 'unlisted', 'standalone_ratio'}
"#,
        ])
        .output()
        .expect("run assistant number form regression");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn python_number_forms() {
    let output = Command::new("python3")
        .args(["python/tests/check_number_forms.py"])
        .current_dir(std::env::current_dir().expect("repository directory"))
        .output()
        .expect("run Python number forms checks");
    assert!(output.status.success(), "{output:?}");
}
