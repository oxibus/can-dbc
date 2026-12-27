use can_dbc_pest::{Pair, Rule};

use crate::ast::{parse_access_type, AccessType, EnvType, NumericValue};
use crate::parser::{
    collect_node_names, expect_empty, inner_str, next, next_optional_rule, next_rule, parse_int,
    parse_min_max_numeric, single_inner_str, validated_inner, DbcError,
};

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EnvironmentVariable {
    pub name: String,
    pub typ: EnvType,
    pub min: NumericValue,
    pub max: NumericValue,
    pub unit: String,
    pub initial_value: NumericValue,
    pub ev_id: i64,
    pub access_type: AccessType,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Vec::is_empty"))]
    pub access_nodes: Vec<String>,
}

impl TryFrom<Pair<'_, Rule>> for EnvironmentVariable {
    type Error = DbcError;

    /// Parse environment variable: `EV_ variable_name : type [min|max] "unit" access_type access_node node_name1 node_name2;`
    fn try_from(value: Pair<'_, Rule>) -> Result<Self, Self::Error> {
        // 1) Validate wrapper and get iterator
        let mut pairs = validated_inner(value, Rule::environment_variable)?;

        // 2) Required: env_var (wrapper containing env_var_name)
        let name = single_inner_str(next_rule(&mut pairs, Rule::env_var)?, Rule::env_var_name)?;

        // 3) Required: env var type (one of three rules)
        let mut typ = next(&mut pairs)?.as_rule().try_into()?;

        // 4) Optional: min_max
        let (mut min, mut max) = (NumericValue::Uint(0), NumericValue::Uint(0));
        if let Some(min_max_pair) = next_optional_rule(&mut pairs, Rule::min_max) {
            (min, max) = parse_min_max_numeric(min_max_pair)?;
        }

        // 5) Optional: unit
        let mut unit = String::new();
        if let Some(unit_pair) = next_optional_rule(&mut pairs, Rule::unit) {
            unit = inner_str(unit_pair);
        }

        // 6) Optional: init_value
        let mut initial_value = NumericValue::Uint(0);
        if let Some(init_pair) = next_optional_rule(&mut pairs, Rule::init_value) {
            initial_value = init_pair.as_str().parse()?;
        }

        // 7) Optional: ev_id
        let mut ev_id = 0i64;
        if let Some(ev_pair) = next_optional_rule(&mut pairs, Rule::ev_id) {
            ev_id = parse_int(&ev_pair)?;
        }

        // 8) Required: access_type
        let (access_type, is_string) =
            parse_access_type(next_rule(&mut pairs, Rule::access_type)?)?;
        if is_string {
            typ = EnvType::String;
        }

        // 9) Remaining: zero or more node_name entries
        let access_nodes = collect_node_names(&mut pairs, Rule::node_name)?;

        expect_empty(&pairs)?;

        Ok(Self {
            name,
            typ,
            min,
            max,
            unit,
            initial_value,
            ev_id,
            access_type,
            access_nodes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::*;

    #[test]
    fn environment_variable_test() {
        // NOTE: "VECTOR_XXX" is not treated in a special way,
        // unlike the "VECTOR__XXX".
        // This might be a bug, but it is consistent with python and other tooling

        let def = r#"
EV_ IUV: 0 [-22|20] "mm" 3 7 DUMMY_NODE_VECTOR0 VECTOR_XXX;
"#;
        let exp = EnvironmentVariable {
            name: "IUV".to_string(),
            typ: EnvType::Integer,
            min: NumericValue::Int(-22),
            max: NumericValue::Uint(20),
            unit: "mm".to_string(),
            initial_value: NumericValue::Uint(3),
            ev_id: 7,
            access_type: AccessType::DummyNodeVector0,
            access_nodes: vec!["VECTOR_XXX".to_string()],
        };
        let val = test_into::<EnvironmentVariable>(def.trim_start(), Rule::environment_variable);
        assert_eq!(val, exp);
    }

    #[test]
    fn fractional_values() {
        let def = r#"EV_ Voltage: 1 [-0.5|1.5] "V" 0.25 3 DUMMY_NODE_VECTOR1 Node0;"#;
        let val = test_into::<EnvironmentVariable>(def, Rule::environment_variable);
        assert_eq!(val.typ, EnvType::Float);
        assert_eq!(val.min, NumericValue::Double(-0.5));
        assert_eq!(val.max, NumericValue::Double(1.5));
        assert_eq!(val.initial_value, NumericValue::Double(0.25));
    }

    #[test]
    fn access_types() {
        let parse = |access: &str| {
            let def = format!(r#"EV_ Name: 0 [0|0] "" 0 2 DUMMY_NODE_VECTOR{access} Node0;"#);
            let pair = parse(&def, Rule::environment_variable).unwrap();
            EnvironmentVariable::try_from(pair).map(|v| (v.typ, v.access_type))
        };
        for (digit, access_type) in [
            (0, AccessType::DummyNodeVector0),
            (1, AccessType::DummyNodeVector1),
            (2, AccessType::DummyNodeVector2),
            (3, AccessType::DummyNodeVector3),
        ] {
            let access = digit.to_string();
            assert_eq!(parse(&access), Ok((EnvType::Integer, access_type)));
            let access = format!("800{digit}");
            assert_eq!(parse(&access), Ok((EnvType::String, access_type)));
        }
        assert_eq!(parse("4"), Err(DbcError::UnknownAccessType(4)));
    }

    #[test]
    fn vector_placeholder_access_node_test() {
        let def = r#"
EV_ IUV: 0 [-22|20] "mm" 3 7 DUMMY_NODE_VECTOR0 Vector__XXX;
"#;
        let val = test_into::<EnvironmentVariable>(def.trim_start(), Rule::environment_variable);
        assert_eq!(val.access_nodes, Vec::<String>::new());
    }
}
