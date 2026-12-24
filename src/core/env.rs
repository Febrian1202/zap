use crate::core::storage::Environment;

// Mengganti pola {{key}} di dalam string `input` dengan nilai dari `env`
pub fn substitute_variables(input: &str, env: Option<&Environment>) -> String {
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

// Tambahkan ini di bagian BAWAH file src/env.rs

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    // Helper function untuk bikin mock environment dengan cepat buat test
    fn create_mock_env() -> Environment {
        let mut vars = HashMap::new();
        vars.insert("host".to_string(), "http://localhost:3000".to_string());
        vars.insert("token".to_string(), "12345".to_string());

        Environment {
            name: "test_env".to_string(),
            vars,
        }
    }

    #[test]
    fn test_substitute_single_variable() {
        let env = create_mock_env();
        let input = "Authorization: Bearer {{token}}";
        let result = substitute_variables(input, Some(&env));

        assert_eq!(result, "Authorization: Bearer 12345");
    }

    #[test]
    fn test_substitute_multiple_variables() {
        let env = create_mock_env();
        let input = "{{host}}/api/data?token={{token}}";
        let result = substitute_variables(input, Some(&env));

        assert_eq!(result, "http://localhost:3000/api/data?token=12345");
    }

    #[test]
    fn test_no_environment_provided() {
        // Kalau env-nya None, string aslinya gak boleh berubah
        let input = "{{host}}/api";
        let result = substitute_variables(input, None);

        assert_eq!(result, "{{host}}/api");
    }

    #[test]
    fn test_variable_not_found_in_env() {
        let env = create_mock_env();
        // {{unknown}} gak ada di mock_env kita, harusnya string aslinya tetep utuh
        let input = "http://api.com/{{unknown}}";
        let result = substitute_variables(input, Some(&env));

        assert_eq!(result, "http://api.com/{{unknown}}");
    }
}
