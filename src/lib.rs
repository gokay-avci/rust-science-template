//! Core library for {{project-name}}.

/// Placeholder operation for the scientific kernel.
///
/// Replace this with the first real operation.
#[must_use]
pub fn calculate(value: f64) -> f64 {
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_value() {
        assert_eq!(calculate(2.0), 2.0);
    }
}
