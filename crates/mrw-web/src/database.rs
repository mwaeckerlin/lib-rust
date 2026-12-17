use crate::secrets::{Secret, read_secret};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    Postgres,
    MySql,
}

impl Dialect {
    pub fn of(url: &str) -> Result<Self, String> {
        let scheme = url.split_once("://").map(|(scheme, _)| scheme).unwrap_or_default();
        match scheme {
            "postgres" | "postgresql" => Ok(Self::Postgres),
            "mysql" | "mariadb" => Ok(Self::MySql),
            _ => Err("the database address must start with postgres://, postgresql://, mysql:// or mariadb://".into()),
        }
    }

    /// Numbers the placeholders of a static statement for PostgreSQL.
    pub fn sql(self, statement: &str) -> String {
        match self {
            Self::MySql => statement.to_owned(),
            Self::Postgres => {
                let mut translated = String::with_capacity(statement.len() + 8);
                let mut parameter = 0;
                for character in statement.chars() {
                    if character == '?' {
                        parameter += 1;
                        translated.push('$');
                        translated.push_str(&parameter.to_string());
                    } else {
                        translated.push(character);
                    }
                }
                translated
            }
        }
    }
}


#[derive(Clone, Debug)]
pub struct DatabaseVariables {
    pub scheme: &'static str,
    pub host: String,
    pub name: String,
    pub user: String,
    pub password: Option<Secret>,
    pub password_file: Option<PathBuf>,
}

impl DatabaseVariables {
    pub fn from_lookup(
        get: impl Fn(&str) -> Option<String>,
        default_name: &str,
        default_user: &str,
    ) -> Result<Option<Self>, String> {
        let (prefix, scheme, name_variable) = match (get("MYSQL_HOST"), get("POSTGRES_HOST")) {
            (None, None) => return Ok(None),
            (Some(_), Some(_)) => return Err("set MYSQL_HOST or POSTGRES_HOST, not both".into()),
            (Some(_), None) => ("MYSQL", "mysql", "MYSQL_DATABASE"),
            (None, Some(_)) => ("POSTGRES", "postgres", "POSTGRES_DB"),
        };
        let variable = |suffix: &str| get(&format!("{prefix}_{suffix}"));
        let password = variable("PASSWORD").map(Secret);
        let password_file = variable("PASSWORD_FILE").map(PathBuf::from);
        match (&password, &password_file) {
            (None, None) => return Err(format!("{prefix}_HOST is set, so {prefix}_PASSWORD or {prefix}_PASSWORD_FILE must be set too")),
            (Some(_), Some(_)) => return Err(format!("set {prefix}_PASSWORD or {prefix}_PASSWORD_FILE, not both")),
            _ => {}
        }
        Ok(Some(Self {
            scheme,
            host: variable("HOST").unwrap_or_default().trim().to_owned(),
            name: get(name_variable).map(|name| name.trim().to_owned()).unwrap_or_else(|| default_name.to_owned()),
            user: variable("USER").map(|user| user.trim().to_owned()).unwrap_or_else(|| default_user.to_owned()),
            password,
            password_file,
        }))
    }

    pub fn resolve_address(&self) -> Result<String, String> {
        let password = match (&self.password, &self.password_file) {
            (Some(password), _) => return self.address(&password.0),
            (None, Some(file)) => read_secret(file)?,
            (None, None) => return Err("the settings need a password for the database".into()),
        };
        self.address(&password)
    }

    pub fn address(&self, password: &str) -> Result<String, String> {
        let prefix = if self.scheme == "mysql" { "MYSQL" } else { "POSTGRES" };
        let mut url = url::Url::parse(&format!("{}://database/", self.scheme)).expect("a constant address");
        let (host, port) = match self.host.rsplit_once(':') {
            Some((host, port)) if !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()) => {
                (host, Some(port.parse::<u16>().map_err(|_| format!("{prefix}_HOST={} names no port", self.host))?))
            }
            _ => (self.host.as_str(), None),
        };
        url.set_host(Some(host)).map_err(|_| format!("{prefix}_HOST={} is no host name", self.host))?;
        url.set_port(port).map_err(|_| format!("{prefix}_HOST={} cannot carry a port", self.host))?;
        url.set_username(&self.user).map_err(|_| format!("{prefix}_USER cannot be part of the database address"))?;
        url.set_password(Some(password)).map_err(|_| format!("the {prefix} password cannot be part of the database address"))?;
        url.set_path(&self.name);
        Ok(url.to_string())
    }
}
