use crate::storage::Environment;

// Mengganti pola {{key}} di dalam string `input` dengan nilai dari `env`
pub fn substitue_variables(input: &str, env: Option<&Environment>) -> String {
    let mut result = input.to_string();

    // Kalau nggak ada environment yang aktif, biarkan string aslinnya
    if let Some(environment) = env {
        // Iterasi semua variable di dalam environment ini
        for (key, value) in &environment.vars {
            // Kita cari pola "{{key}}"
            let placeholder = format!("{{{{{}}}}}", key);

            // Kita replace semua kemunculan placeholder dengan valuenya
            result = result.replace(&placeholder, value);
        }
    }
    result
}
