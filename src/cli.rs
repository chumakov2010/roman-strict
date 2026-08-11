use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Int,
    Roman,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub value: String,
    pub target: Target,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    MissingValue,
    MissingTarget,
    MissingTargetValue,
    UnknownTarget(String),
    UnknownFlag(String),
    ExtraArgument(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::MissingValue => write!(f, "missing value"),
            CliError::MissingTarget => write!(f, "missing --to target"),
            CliError::MissingTargetValue => write!(f, "missing value after --to"),
            CliError::UnknownTarget(value) => write!(f, "unknown target: {value}"),
            CliError::UnknownFlag(flag) => write!(f, "unknown flag: {flag}"),
            CliError::ExtraArgument(value) => write!(f, "unexpected argument: {value}"),
        }
    }
}

impl std::error::Error for CliError {}

pub fn parse<I>(args: I) -> Result<Options, CliError>
where
    I: IntoIterator<Item = String>,
{
    let mut value = None;
    let mut target = None;
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--to" => {
                let raw = iter.next().ok_or(CliError::MissingTargetValue)?;
                let parsed = match raw.as_str() {
                    "int" => Target::Int,
                    "roman" => Target::Roman,
                    other => return Err(CliError::UnknownTarget(other.to_string())),
                };
                target = Some(parsed);
            }
            flag if flag.starts_with('-') => return Err(CliError::UnknownFlag(flag.to_string())),
            positional => {
                if value.is_some() {
                    return Err(CliError::ExtraArgument(positional.to_string()));
                }
                value = Some(positional.to_string());
            }
        }
    }

    let value = value.ok_or(CliError::MissingValue)?;
    let target = target.ok_or(CliError::MissingTarget)?;
    Ok(Options { value, target })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn parses_int_target() {
        let options = parse(args(&["MCMXCIV", "--to", "int"])).unwrap();
        assert_eq!(options.value, "MCMXCIV");
        assert_eq!(options.target, Target::Int);
    }

    #[test]
    fn parses_roman_target() {
        let options = parse(args(&["1994", "--to", "roman"])).unwrap();
        assert_eq!(options.target, Target::Roman);
    }

    #[test]
    fn rejects_missing_target() {
        assert_eq!(parse(args(&["IV"])), Err(CliError::MissingTarget));
    }

    #[test]
    fn rejects_unknown_target() {
        assert_eq!(
            parse(args(&["IV", "--to", "hex"])),
            Err(CliError::UnknownTarget("hex".to_string()))
        );
    }
}
