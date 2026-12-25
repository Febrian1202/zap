use crate::core::error::ZapError;
use crate::core::storage::Environment;

/// Ganti setiap `{{nama}}` di `input` dengan nilainya di `env`.
///
/// Variabel yang tidak ada, atau dipakai tanpa environment, menghasilkan error
/// yang menyebut namanya. Nilai hasil penggantian tidak diproses lagi.
pub fn substitute_variables(input: &str, env: Option<&Environment>) -> Result<String, ZapError> {
    replace_variables(input, |name, _| lookup(name, env))
}

/// Ganti setiap `{{nama}}` dengan hasil `value`, yang menerima nama itu dan posisi
/// byte penggantinya di teks hasil.
pub(super) fn replace_variables<'a>(
    input: &str,
    mut value: impl FnMut(&str, usize) -> Result<&'a str, ZapError>,
) -> Result<String, ZapError> {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;

    while let Some((before, after)) = rest.split_once("}}") {
        // Ambil `{{` yang terdekat, supaya `{{{nama}}}` tetap terbaca sebagai `{{nama}}`.
        match before.rsplit_once("{{") {
            Some((text, name)) if !name.is_empty() => {
                result.push_str(text);
                let value = value(name, result.len())?;
                result.push_str(value);
                rest = after;
            }
            _ => {
                // `}}` tanpa pasangan. Maju satu karakter saja, karena `}` berikutnya
                // masih teks biasa.
                result.push_str(before);
                result.push('}');
                rest = &rest[before.len() + 1..];
            }
        }
    }

    result.push_str(rest);
    Ok(result)
}

fn lookup<'a>(name: &str, env: Option<&'a Environment>) -> Result<&'a str, ZapError> {
    let env = env.ok_or_else(|| ZapError::EnvironmentNotSelected(name.to_string()))?;
    env.vars
        .get(name)
        .map(String::as_str)
        .ok_or_else(|| ZapError::UnknownVariable {
            name: name.to_string(),
            environment: env.name.clone(),
        })
}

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
    fn known_variables_are_replaced() {
        let env = create_mock_env();

        for (input, expected) in [
            (
                "Authorization: Bearer {{token}}",
                "Authorization: Bearer 12345",
            ),
            (
                "{{host}}/api/data?token={{token}}",
                "http://localhost:3000/api/data?token=12345",
            ),
            // Kurung kurawal JSON boleh menempel pada variabel.
            (r#"{"data":{"id":{{token}}}}"#, r#"{"data":{"id":12345}}"#),
            ("{{{token}}}", "{12345}"),
        ] {
            assert_eq!(substitute_variables(input, Some(&env)).unwrap(), expected);
        }
    }

    #[test]
    fn text_without_variables_is_unchanged() {
        for input in [
            "",
            "http://api.com/",
            r#"{"a":{"b":{}}}"#,
            "{{",
            "a }} b",
            "{{}}",
        ] {
            assert_eq!(substitute_variables(input, None).unwrap(), input);
        }
    }

    #[test]
    fn unknown_variable_is_an_error_naming_it_and_the_environment() {
        let env = create_mock_env();

        let error = substitute_variables("{{host}}/{{tokne}}", Some(&env)).unwrap_err();

        assert_eq!(
            error.to_string(),
            "{{tokne}} tidak ada di environment test_env, request tidak dikirim"
        );
    }

    #[test]
    fn variable_without_environment_is_an_error_naming_it() {
        let error = substitute_variables("{{host}}/api", None).unwrap_err();

        assert_eq!(
            error.to_string(),
            "{{host}} butuh environment, request tidak dikirim"
        );
    }

    #[test]
    fn placeholder_inside_a_value_is_not_expanded_again() {
        let env = Environment {
            name: "test_env".to_string(),
            vars: HashMap::from([
                ("a".to_string(), "{{b}}".to_string()),
                ("b".to_string(), "{{a}}".to_string()),
            ]),
        };

        assert_eq!(
            substitute_variables("{{a}} {{b}}", Some(&env)).unwrap(),
            "{{b}} {{a}}"
        );
    }
}
