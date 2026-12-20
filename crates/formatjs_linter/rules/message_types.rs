use crate::diagnostic::LintDiagnostic;
use crate::rules::LintContext;
use crate::type_context::{PlaceholderExpectedType as ExpectedType, TypeCheckOutcome};
use crate::util::{get_property_key_name, get_static_string, is_formatted_message_jsx};
use formatjs_icu_messageformat_parser::{MessageFormatElement, Parser as IcuParser, ParserOptions};
use oxc_ast::ast::{
    BinaryOperator, CallExpression, Expression, JSXAttributeItem, JSXAttributeName,
    JSXAttributeValue, JSXOpeningElement, ObjectExpression, ObjectPropertyKind, TSType, TSTypeName,
    UnaryOperator,
};
use oxc_span::{GetSpan, Span};
use std::collections::{BTreeMap, BTreeSet};

const RULE: &str = "enforce-message-types";

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct PlaceholderKinds {
    number: bool,
    date: bool,
    select: bool,
    tag: bool,
}

impl PlaceholderKinds {
    fn kind_count(self) -> usize {
        usize::from(self.number)
            + usize::from(self.date)
            + usize::from(self.select)
            + usize::from(self.tag)
    }

    fn expected_type(self) -> Result<ExpectedType, ()> {
        match self.kind_count() {
            0 => Ok(ExpectedType::Any),
            1 => {
                if self.number {
                    Ok(ExpectedType::NumberOrBigInt)
                } else if self.date {
                    Ok(ExpectedType::DateOrNumber)
                } else if self.select {
                    Ok(ExpectedType::String)
                } else {
                    Ok(ExpectedType::TagFunction)
                }
            }
            2 if self.number && self.date => Ok(ExpectedType::NumberOnly),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InferredType {
    Number,
    BigInt,
    String,
    Boolean,
    Null,
    Undefined,
    Date,
    Function,
    Object,
    Array,
    Jsx,
    Regex,
    Unknown,
}

impl InferredType {
    fn display_name(self) -> &'static str {
        match self {
            Self::Number => "number",
            Self::BigInt => "bigint",
            Self::String => "string",
            Self::Boolean => "boolean",
            Self::Null => "null",
            Self::Undefined => "undefined",
            Self::Date => "Date",
            Self::Function => "function",
            Self::Object => "object",
            Self::Array => "array",
            Self::Jsx => "JSX element",
            Self::Regex => "RegExp",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Default, Clone)]
struct SelectConstraint {
    has_other: bool,
    explicit_cases: BTreeSet<String>,
}

fn collect_message_arguments(
    elements: &[MessageFormatElement],
    out: &mut BTreeMap<String, PlaceholderKinds>,
    select_constraints: &mut BTreeMap<String, Vec<SelectConstraint>>,
) {
    for el in elements {
        match el {
            MessageFormatElement::Literal(_) | MessageFormatElement::Pound(_) => {}
            MessageFormatElement::Argument(a) => {
                out.entry(a.value.clone()).or_default();
            }
            MessageFormatElement::Number(n) => {
                out.entry(n.value.clone()).or_default().number = true;
            }
            MessageFormatElement::Plural(p) => {
                out.entry(p.value.clone()).or_default().number = true;
                for opt in p.options.values() {
                    collect_message_arguments(&opt.value, out, select_constraints);
                }
            }
            MessageFormatElement::Date(d) => {
                out.entry(d.value.clone()).or_default().date = true;
            }
            MessageFormatElement::Time(t) => {
                out.entry(t.value.clone()).or_default().date = true;
            }
            MessageFormatElement::Select(s) => {
                out.entry(s.value.clone()).or_default().select = true;
                let mut constraint = SelectConstraint::default();
                for key in s.options.keys() {
                    if key == "other" {
                        constraint.has_other = true;
                    } else {
                        constraint.explicit_cases.insert(key.clone());
                    }
                }
                select_constraints
                    .entry(s.value.clone())
                    .or_default()
                    .push(constraint);
                for opt in s.options.values() {
                    collect_message_arguments(&opt.value, out, select_constraints);
                }
            }
            MessageFormatElement::Tag(t) => {
                out.entry(t.value.clone()).or_default().tag = true;
                collect_message_arguments(&t.children, out, select_constraints);
            }
        }
    }
}

fn check_select_literal_values(
    placeholder: &str,
    literals: &[String],
    constraints: &[SelectConstraint],
) -> Vec<String> {
    let mut messages = Vec::new();
    for constraint in constraints {
        if constraint.has_other || constraint.explicit_cases.is_empty() {
            continue;
        }
        let unmatched: Vec<&str> = literals
            .iter()
            .filter(|lit| !constraint.explicit_cases.contains(lit.as_str()))
            .map(String::as_str)
            .collect();
        if unmatched.is_empty() {
            continue;
        }
        let expected_list = constraint
            .explicit_cases
            .iter()
            .map(|c| format!("\"{c}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let msg = if unmatched.len() == 1 {
            format!(
                "Value \"{}\" for select placeholder \"{placeholder}\" does not match any case (expected one of: {expected_list}).",
                unmatched[0]
            )
        } else {
            let unmatched_list = unmatched
                .iter()
                .map(|u| format!("\"{u}\""))
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "Values {unmatched_list} for select placeholder \"{placeholder}\" do not match any case (expected one of: {expected_list})."
            )
        };
        messages.push(msg);
    }
    messages
}

fn unwrap_ts_and_parens<'a>(mut expr: &'a Expression<'a>) -> &'a Expression<'a> {
    loop {
        expr = expr.without_parentheses();
        match expr {
            Expression::TSAsExpression(e) => expr = &e.expression,
            Expression::TSSatisfiesExpression(e) => expr = &e.expression,
            Expression::TSNonNullExpression(e) => expr = &e.expression,
            Expression::TSTypeAssertion(e) => expr = &e.expression,
            _ => return expr,
        }
    }
}

fn infer_ts_type(ts_type: &TSType<'_>) -> Option<InferredType> {
    match ts_type {
        TSType::TSNumberKeyword(_) => Some(InferredType::Number),
        TSType::TSBigIntKeyword(_) => Some(InferredType::BigInt),
        TSType::TSStringKeyword(_) => Some(InferredType::String),
        TSType::TSBooleanKeyword(_) => Some(InferredType::Boolean),
        TSType::TSNullKeyword(_) => Some(InferredType::Null),
        TSType::TSUndefinedKeyword(_) => Some(InferredType::Undefined),
        TSType::TSTypeReference(r) => match &r.type_name {
            TSTypeName::IdentifierReference(id) if id.name.as_str() == "Date" => {
                Some(InferredType::Date)
            }
            _ => None,
        },
        _ => None,
    }
}

fn infer_expression_type(expr: &Expression<'_>) -> InferredType {
    match expr.without_parentheses() {
        Expression::NumericLiteral(_) => InferredType::Number,
        Expression::BigIntLiteral(_) => InferredType::BigInt,
        Expression::StringLiteral(_) | Expression::TemplateLiteral(_) => InferredType::String,
        Expression::BooleanLiteral(_) => InferredType::Boolean,
        Expression::NullLiteral(_) => InferredType::Null,
        Expression::RegExpLiteral(_) => InferredType::Regex,
        Expression::Identifier(id) if id.name.as_str() == "undefined" => InferredType::Undefined,
        Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_) => {
            InferredType::Function
        }
        Expression::ObjectExpression(_) => InferredType::Object,
        Expression::ArrayExpression(_) => InferredType::Array,
        Expression::JSXElement(_) | Expression::JSXFragment(_) => InferredType::Jsx,
        Expression::TSAsExpression(e) => infer_ts_type(&e.type_annotation)
            .unwrap_or_else(|| infer_expression_type(&e.expression)),
        Expression::TSTypeAssertion(e) => infer_ts_type(&e.type_annotation)
            .unwrap_or_else(|| infer_expression_type(&e.expression)),
        Expression::TSSatisfiesExpression(e) => infer_expression_type(&e.expression),
        Expression::TSNonNullExpression(e) => infer_expression_type(&e.expression),
        Expression::UnaryExpression(u) => match u.operator {
            UnaryOperator::UnaryPlus | UnaryOperator::BitwiseNot => InferredType::Number,
            UnaryOperator::UnaryNegation => match infer_expression_type(&u.argument) {
                InferredType::BigInt => InferredType::BigInt,
                _ => InferredType::Number,
            },
            UnaryOperator::LogicalNot => InferredType::Boolean,
            UnaryOperator::Typeof => InferredType::String,
            UnaryOperator::Void => InferredType::Undefined,
            UnaryOperator::Delete => InferredType::Boolean,
        },
        Expression::BinaryExpression(b) => match b.operator {
            BinaryOperator::Equality
            | BinaryOperator::Inequality
            | BinaryOperator::StrictEquality
            | BinaryOperator::StrictInequality
            | BinaryOperator::LessThan
            | BinaryOperator::LessEqualThan
            | BinaryOperator::GreaterThan
            | BinaryOperator::GreaterEqualThan
            | BinaryOperator::In
            | BinaryOperator::Instanceof => InferredType::Boolean,
            BinaryOperator::Addition => {
                let left = infer_expression_type(&b.left);
                let right = infer_expression_type(&b.right);
                if left == InferredType::String || right == InferredType::String {
                    InferredType::String
                } else if left == InferredType::Number && right == InferredType::Number {
                    InferredType::Number
                } else if left == InferredType::BigInt && right == InferredType::BigInt {
                    InferredType::BigInt
                } else {
                    InferredType::Unknown
                }
            }
            BinaryOperator::Subtraction
            | BinaryOperator::Multiplication
            | BinaryOperator::Division
            | BinaryOperator::Remainder
            | BinaryOperator::Exponential
            | BinaryOperator::ShiftLeft
            | BinaryOperator::ShiftRight
            | BinaryOperator::ShiftRightZeroFill
            | BinaryOperator::BitwiseOR
            | BinaryOperator::BitwiseXOR
            | BinaryOperator::BitwiseAnd => {
                let left = infer_expression_type(&b.left);
                let right = infer_expression_type(&b.right);
                if left == InferredType::BigInt || right == InferredType::BigInt {
                    InferredType::BigInt
                } else {
                    InferredType::Number
                }
            }
        },
        Expression::NewExpression(n) => match n.callee.without_parentheses() {
            Expression::Identifier(id) if id.name.as_str() == "Date" => InferredType::Date,
            Expression::Identifier(id) if id.name.as_str() == "RegExp" => InferredType::Regex,
            _ => InferredType::Unknown,
        },
        Expression::CallExpression(c) => match c.callee.without_parentheses() {
            Expression::Identifier(id) => match id.name.as_str() {
                "Number" | "parseInt" | "parseFloat" => InferredType::Number,
                "BigInt" => InferredType::BigInt,
                "String" => InferredType::String,
                "Boolean" => InferredType::Boolean,
                "Date" => InferredType::String,
                _ => InferredType::Unknown,
            },
            Expression::StaticMemberExpression(m) => {
                if let Expression::Identifier(obj) = m.object.without_parentheses() {
                    match (obj.name.as_str(), m.property.name.as_str()) {
                        ("Date", "now" | "parse" | "UTC") => InferredType::Number,
                        ("Math", _) => InferredType::Number,
                        _ => InferredType::Unknown,
                    }
                } else {
                    InferredType::Unknown
                }
            }
            _ => InferredType::Unknown,
        },
        Expression::ConditionalExpression(c) => {
            let cons = infer_expression_type(&c.consequent);
            let alt = infer_expression_type(&c.alternate);
            if cons == alt {
                cons
            } else {
                InferredType::Unknown
            }
        }
        _ => InferredType::Unknown,
    }
}

fn check_type_compatibility(
    expected: ExpectedType,
    inferred: InferredType,
    placeholder: &str,
) -> Option<String> {
    if inferred == InferredType::Unknown {
        return None;
    }
    match expected {
        ExpectedType::Any => None,
        ExpectedType::NumberOrBigInt => match inferred {
            InferredType::Number | InferredType::BigInt => None,
            _ => Some(format!(
                "Value for placeholder \"{placeholder}\" must be a number or bigint, got {}.",
                inferred.display_name()
            )),
        },
        ExpectedType::NumberOnly => match inferred {
            InferredType::Number => None,
            _ => Some(format!(
                "Value for placeholder \"{placeholder}\" must be a number, got {}.",
                inferred.display_name()
            )),
        },
        ExpectedType::DateOrNumber => match inferred {
            InferredType::Date | InferredType::Number => None,
            _ => Some(format!(
                "Value for placeholder \"{placeholder}\" must be a Date or number, got {}.",
                inferred.display_name()
            )),
        },
        ExpectedType::String => match inferred {
            InferredType::String => None,
            _ => Some(format!(
                "Value for placeholder \"{placeholder}\" must be a string, got {}.",
                inferred.display_name()
            )),
        },
        ExpectedType::TagFunction => match inferred {
            InferredType::Function => None,
            _ => Some(format!(
                "Value for tag placeholder \"{placeholder}\" must be a function, got {}.",
                inferred.display_name()
            )),
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn check_message_and_values(
    ctx: &mut LintContext<'_>,
    default_msg: &str,
    default_msg_span: Span,
    ignore_tag: bool,
    values_present: bool,
    values_expr: Option<&Expression<'_>>,
    values_obj: Option<&ObjectExpression<'_>>,
    is_referenced_descriptor: bool,
) {
    let severity = ctx.config.rules.enforce_message_types.severity;
    if !severity.is_enabled() {
        return;
    }

    let parse_opts = ParserOptions {
        ignore_tag,
        ..ParserOptions::default()
    };
    let ast = match IcuParser::new(default_msg, parse_opts).parse() {
        Ok(ast) => ast,
        Err(err) => {
            if !is_referenced_descriptor {
                ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    format!("Failed to parse message string {:?}", err.kind),
                    default_msg_span,
                ));
            }
            return;
        }
    };

    let mut args = BTreeMap::new();
    let mut select_constraints = BTreeMap::new();
    collect_message_arguments(&ast, &mut args, &mut select_constraints);

    let mut expected_by_name: BTreeMap<String, ExpectedType> = BTreeMap::new();
    for (name, kinds) in args {
        match kinds.expected_type() {
            Ok(expected) => {
                expected_by_name.insert(name, expected);
            }
            Err(()) => {
                if !is_referenced_descriptor {
                    ctx.report(LintDiagnostic::new(
                        RULE,
                        severity,
                        format!("Incompatible uses of argument \"{name}\" in ICU message."),
                        default_msg_span,
                    ));
                }
            }
        }
    }

    // Mirror `checkPlaceholders` from `eslint-plugin-formatjs/rules/enforce-message-types.ts`:
    // check for missing placeholders when values is absent, a static object without spread,
    // or a dynamic/spread object whose closed property set is resolved via `tsrs`.
    let has_dynamic_values = values_present && values_obj.is_none();
    let has_spread = values_obj.is_some_and(|obj| {
        obj.properties
            .iter()
            .any(|p| matches!(p, ObjectPropertyKind::SpreadProperty(_)))
    });

    let resolved_values_props = if (has_dynamic_values || has_spread)
        && let Some(expr) = values_expr
        && let Some(tc) = ctx.type_ctx.as_mut()
    {
        tc.resolve_object_properties(expr.span())
    } else {
        None
    };

    if !expected_by_name.is_empty() {
        let provided_keys: Option<std::collections::BTreeSet<String>> =
            if !has_dynamic_values && !has_spread {
                Some(
                    values_obj
                        .map(|obj| {
                            obj.properties
                                .iter()
                                .filter_map(|p| match p {
                                    ObjectPropertyKind::ObjectProperty(prop) => {
                                        get_property_key_name(&prop.key, false)
                                    }
                                    ObjectPropertyKind::MethodProperty(m) => {
                                        get_property_key_name(&m.key, false)
                                    }
                                    ObjectPropertyKind::SpreadProperty(_) => None,
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                )
            } else {
                resolved_values_props
                    .as_ref()
                    .map(|props| props.iter().map(|p| p.name.clone()).collect())
            };

        if let Some(provided_keys) = provided_keys {
            let missing: Vec<&str> = expected_by_name
                .keys()
                .filter(|k| !provided_keys.contains(k.as_str()))
                .map(String::as_str)
                .collect();
            if !missing.is_empty() {
                ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    format!(
                        "Missing value(s) for the following placeholders: {}",
                        missing.join(", ")
                    ),
                    default_msg_span,
                ));
            }
        }
    }

    let mut explicitly_checked_keys = std::collections::BTreeSet::new();
    if let Some(values_obj) = values_obj {
        for prop in &values_obj.properties {
            match prop {
                ObjectPropertyKind::ObjectProperty(p) => {
                    let Some(key) = get_property_key_name(&p.key, false) else {
                        continue;
                    };
                    explicitly_checked_keys.insert(key.clone());
                    let Some(&expected) = expected_by_name.get(&key) else {
                        continue;
                    };
                    let outcome = ctx
                        .type_ctx
                        .as_mut()
                        .map(|tc| tc.check_placeholder_type(p.value.span(), expected, &key))
                        .unwrap_or(TypeCheckOutcome::Indeterminate);
                    match outcome {
                        TypeCheckOutcome::Compatible => {
                            if expected == ExpectedType::String
                                && let Some(constraints) = select_constraints.get(&key)
                                && let Some(tc) = ctx.type_ctx.as_mut()
                                && let Some(literals) =
                                    tc.finite_string_literals_at_span(p.value.span())
                            {
                                for msg in check_select_literal_values(&key, &literals, constraints)
                                {
                                    ctx.report(LintDiagnostic::new(
                                        RULE,
                                        severity,
                                        msg,
                                        p.value.span(),
                                    ));
                                }
                            }
                        }
                        TypeCheckOutcome::Incompatible(msg) => {
                            ctx.report(LintDiagnostic::new(RULE, severity, msg, p.value.span()));
                        }
                        TypeCheckOutcome::Indeterminate => {
                            let inferred = infer_expression_type(&p.value);
                            if let Some(msg) = check_type_compatibility(expected, inferred, &key) {
                                ctx.report(LintDiagnostic::new(
                                    RULE,
                                    severity,
                                    msg,
                                    p.value.span(),
                                ));
                            }
                        }
                    }
                }
                ObjectPropertyKind::MethodProperty(m) => {
                    let Some(key) = get_property_key_name(&m.key, false) else {
                        continue;
                    };
                    explicitly_checked_keys.insert(key.clone());
                    let Some(&expected) = expected_by_name.get(&key) else {
                        continue;
                    };
                    if let Some(msg) =
                        check_type_compatibility(expected, InferredType::Function, &key)
                    {
                        ctx.report(LintDiagnostic::new(RULE, severity, msg, m.span));
                    }
                }
                ObjectPropertyKind::SpreadProperty(_) => {}
            }
        }
    }

    if let Some(resolved_props) = resolved_values_props
        && let Some(expr) = values_expr
    {
        let expr_span = expr.span();
        for prop in &resolved_props {
            if explicitly_checked_keys.contains(&prop.name) {
                continue;
            }
            let Some(&expected) = expected_by_name.get(&prop.name) else {
                continue;
            };
            if let Some(tc) = ctx.type_ctx.as_mut() {
                match tc.check_resolved_property_type(prop, expected, &prop.name) {
                    TypeCheckOutcome::Incompatible(msg) => {
                        ctx.report(LintDiagnostic::new(RULE, severity, msg, expr_span));
                    }
                    TypeCheckOutcome::Compatible => {
                        if expected == ExpectedType::String
                            && let Some(constraints) = select_constraints.get(&prop.name)
                            && let Some(literals) =
                                tc.resolved_property_finite_string_literals(prop)
                        {
                            for msg in
                                check_select_literal_values(&prop.name, &literals, constraints)
                            {
                                ctx.report(LintDiagnostic::new(RULE, severity, msg, expr_span));
                            }
                        }
                    }
                    TypeCheckOutcome::Indeterminate => {}
                }
            }
        }
    }
}

fn extract_ignore_tag_from_options_obj(obj: &ObjectExpression<'_>) -> Option<bool> {
    for prop in &obj.properties {
        let ObjectPropertyKind::ObjectProperty(p) = prop else {
            continue;
        };
        let Some(key) = get_property_key_name(&p.key, false) else {
            continue;
        };
        if key == "ignoreTag"
            && let Expression::BooleanLiteral(b) = unwrap_ts_and_parens(&p.value)
        {
            return Some(b.value);
        }
    }
    None
}

pub fn check_call_message_types(ctx: &mut LintContext<'_>, call: &CallExpression<'_>) {
    if !ctx.config.rules.enforce_message_types.severity.is_enabled() {
        return;
    }
    if !ctx.is_format_message_call(call) {
        return;
    }

    let Some(first_arg) = call.arguments.first().and_then(|a| a.as_expression()) else {
        return;
    };

    let (default_msg, default_msg_span, is_referenced_descriptor) =
        match unwrap_ts_and_parens(first_arg) {
            Expression::ObjectExpression(desc_obj) => {
                let mut found = None;
                for prop in &desc_obj.properties {
                    let ObjectPropertyKind::ObjectProperty(p) = prop else {
                        continue;
                    };
                    let Some(key) = get_property_key_name(&p.key, false) else {
                        continue;
                    };
                    if key == "defaultMessage" {
                        let val = unwrap_ts_and_parens(&p.value);
                        if let Some(s) = get_static_string(val) {
                            found = Some((s, p.value.span(), false));
                        }
                        break;
                    }
                }
                let Some(found) = found else {
                    return;
                };
                found
            }
            _ => {
                let arg_span = first_arg.without_parentheses().span();
                let Some(resolved) = ctx
                    .type_ctx
                    .as_mut()
                    .and_then(|tc| tc.resolve_referenced_descriptor(arg_span))
                else {
                    return;
                };
                (resolved.default_message, arg_span, true)
            }
        };

    let ignore_tag = call
        .arguments
        .get(2)
        .and_then(|a| a.as_expression())
        .and_then(|e| match unwrap_ts_and_parens(e) {
            Expression::ObjectExpression(obj) => extract_ignore_tag_from_options_obj(obj),
            _ => None,
        })
        .unwrap_or(ctx.config.settings.ignore_tag);

    let values_arg = call.arguments.get(1).and_then(|a| a.as_expression());
    let values_present = values_arg.is_some();
    let values_obj = values_arg.and_then(|e| match unwrap_ts_and_parens(e) {
        Expression::ObjectExpression(obj) => Some(obj.as_ref()),
        _ => None,
    });

    check_message_and_values(
        ctx,
        &default_msg,
        default_msg_span,
        ignore_tag,
        values_present,
        values_arg,
        values_obj,
        is_referenced_descriptor,
    );
}

pub fn check_jsx_message_types(ctx: &mut LintContext<'_>, opening: &JSXOpeningElement<'_>) {
    if !ctx.config.rules.enforce_message_types.severity.is_enabled() {
        return;
    }
    if !is_formatted_message_jsx(opening, &ctx.config.settings) {
        return;
    }

    let mut default_msg: Option<(String, Span)> = None;
    let mut spread_spans: Vec<Span> = Vec::new();
    let mut explicit_values = false;
    let mut values_expr: Option<&Expression<'_>> = None;
    let mut values_obj: Option<&ObjectExpression<'_>> = None;
    let mut ignore_tag: Option<bool> = None;

    for attr_item in &opening.attributes {
        let JSXAttributeItem::Attribute(attr) = attr_item else {
            if let JSXAttributeItem::SpreadAttribute(spread) = attr_item {
                spread_spans.push(spread.argument.without_parentheses().span());
            }
            continue;
        };
        let JSXAttributeName::Identifier(ident) = &attr.name else {
            continue;
        };
        match ident.name.as_str() {
            "defaultMessage" => match &attr.value {
                Some(JSXAttributeValue::StringLiteral(s)) => {
                    if let Some(val) = s.value.as_str() {
                        default_msg = Some((val.to_string(), s.span));
                    }
                }
                Some(JSXAttributeValue::ExpressionContainer(ec)) => {
                    if let Some(expr) = ec.expression.as_expression()
                        && let Some(val) = get_static_string(unwrap_ts_and_parens(expr))
                    {
                        default_msg = Some((val, expr.span()));
                    }
                }
                _ => {}
            },
            "values" => {
                explicit_values = true;
                if let Some(JSXAttributeValue::ExpressionContainer(ec)) = &attr.value
                    && let Some(expr) = ec.expression.as_expression()
                {
                    values_expr = Some(expr);
                    if let Expression::ObjectExpression(obj) = unwrap_ts_and_parens(expr) {
                        values_obj = Some(obj.as_ref());
                    }
                }
            }
            "ignoreTag" => match &attr.value {
                None => ignore_tag = Some(true),
                Some(JSXAttributeValue::ExpressionContainer(ec)) => {
                    if let Some(expr) = ec.expression.as_expression()
                        && let Expression::BooleanLiteral(b) = unwrap_ts_and_parens(expr)
                    {
                        ignore_tag = Some(b.value);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    let mut is_referenced_descriptor = false;
    if default_msg.is_none() && !spread_spans.is_empty() {
        for &spread_span in spread_spans.iter().rev() {
            if let Some(resolved) = ctx
                .type_ctx
                .as_mut()
                .and_then(|tc| tc.resolve_referenced_descriptor(spread_span))
            {
                default_msg = Some((resolved.default_message, spread_span));
                is_referenced_descriptor = true;
                break;
            }
        }
    }

    let Some((default_msg, default_msg_span)) = default_msg else {
        return;
    };

    let values_present = if explicit_values {
        true
    } else if spread_spans.is_empty() {
        false
    } else if let Some(tc) = ctx.type_ctx.as_mut() {
        spread_spans
            .iter()
            .any(|&s| !tc.object_definitely_lacks_property(s, "values"))
    } else {
        true
    };

    check_message_and_values(
        ctx,
        &default_msg,
        default_msg_span,
        ignore_tag.unwrap_or(ctx.config.settings.ignore_tag),
        values_present,
        values_expr,
        values_obj,
        is_referenced_descriptor,
    );
}

#[cfg(test)]
mod tests {
    use crate::config::{LintConfig, RuleEntry};
    use crate::diagnostic::LintDiagnostic;
    use crate::visitor::lint_source;
    use oxc_span::SourceType;

    fn lint_tsx(src: &str) -> Vec<LintDiagnostic> {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_message_types = RuleEntry::error();
        lint_source(src, SourceType::tsx(), &cfg)
    }

    #[test]
    fn valid_number_and_plural_values() {
        let src = r#"
            intl.formatMessage(
                { defaultMessage: "You have {count, plural, one {# item} other {# items}} worth {price, number}" },
                { count: 3, price: 19.99 }
            );
            intl.formatMessage(
                { defaultMessage: "Total: {total, number}" },
                { total: 42n }
            );
            intl.formatMessage(
                { defaultMessage: "Negative: {n, number}" },
                { n: -5 }
            );
        "#;
        assert!(lint_tsx(src).is_empty());
    }

    #[test]
    fn invalid_string_for_number_and_plural() {
        let src = r#"
            intl.formatMessage(
                { defaultMessage: "{count, plural, one {# item} other {# items}}" },
                { count: "three" }
            );
        "#;
        let diags = lint_tsx(src);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "enforce-message-types");
        assert!(diags[0].message.contains("count"));
        assert!(diags[0].message.contains("number or bigint"));
        assert!(diags[0].message.contains("string"));
    }

    #[test]
    fn valid_and_invalid_date_time_values() {
        let valid = r#"
            intl.formatMessage(
                { defaultMessage: "On {d, date} at {t, time}" },
                { d: new Date(), t: Date.now() }
            );
        "#;
        assert!(lint_tsx(valid).is_empty());

        let invalid = r#"
            intl.formatMessage(
                { defaultMessage: "On {d, date} at {t, time}" },
                { d: "2026-01-01", t: true }
            );
        "#;
        let diags = lint_tsx(invalid);
        assert_eq!(diags.len(), 2);
        assert!(diags[0].message.contains("Date or number"));
        assert!(diags[1].message.contains("Date or number"));
    }

    #[test]
    fn valid_and_invalid_select_values() {
        let valid = r#"
            intl.formatMessage(
                { defaultMessage: "{gender, select, male {He} female {She} other {They}}" },
                { gender: "female" }
            );
        "#;
        assert!(lint_tsx(valid).is_empty());

        let invalid = r#"
            intl.formatMessage(
                { defaultMessage: "{gender, select, male {He} female {She} other {They}}" },
                { gender: 123 }
            );
        "#;
        let diags = lint_tsx(invalid);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("string"));
        assert!(diags[0].message.contains("number"));
    }

    #[test]
    fn valid_and_invalid_tag_values() {
        let valid = r#"
            intl.formatMessage(
                { defaultMessage: "Hello <b>world</b> and <i>you</i>" },
                { b: (chunks) => <b>{chunks}</b>, i(chunks) { return <i>{chunks}</i>; } }
            );
        "#;
        assert!(lint_tsx(valid).is_empty());

        let invalid = r#"
            intl.formatMessage(
                { defaultMessage: "Hello <b>world</b>" },
                { b: <b>world</b> }
            );
        "#;
        let diags = lint_tsx(invalid);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("tag placeholder \"b\""));
        assert!(diags[0].message.contains("function"));
        assert!(diags[0].message.contains("JSX element"));
    }

    #[test]
    fn jsx_formatted_message_checks_values() {
        let valid = r#"
            const el = (
                <FormattedMessage
                    defaultMessage="Count {n, number} on {d, date} <b>bold</b>"
                    values={{ n: 10, d: new Date(), b: (c) => <strong>{c}</strong> }}
                />
            );
        "#;
        assert!(lint_tsx(valid).is_empty());

        let invalid = r#"
            const el = (
                <FormattedMessage
                    defaultMessage="Count {n, number} <b>bold</b>"
                    values={{ n: "ten", b: "not a fn" }}
                />
            );
        "#;
        let diags = lint_tsx(invalid);
        assert_eq!(diags.len(), 2);
        assert!(diags[0].message.contains("\"n\""));
        assert!(diags[1].message.contains("\"b\""));
    }

    #[test]
    fn incompatible_placeholder_uses_in_same_message() {
        let src = r#"
            intl.formatMessage(
                { defaultMessage: "{x, number} {x, select, a {A} other {B}}" },
                { x: 1 }
            );
        "#;
        let diags = lint_tsx(src);
        assert_eq!(diags.len(), 1);
        assert!(
            diags[0]
                .message
                .contains("Incompatible uses of argument \"x\"")
        );
    }

    #[test]
    fn number_and_date_intersection_requires_number_only() {
        let ok = r#"
            intl.formatMessage(
                { defaultMessage: "{ts, number} ({ts, date})" },
                { ts: 1700000000000 }
            );
        "#;
        assert!(lint_tsx(ok).is_empty());

        let bad_date = r#"
            intl.formatMessage(
                { defaultMessage: "{ts, number} ({ts, date})" },
                { ts: new Date() }
            );
        "#;
        let diags = lint_tsx(bad_date);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("must be a number"));
    }

    #[test]
    fn unknown_dynamic_expressions_do_not_false_positive() {
        let src = r#"
            intl.formatMessage(
                { defaultMessage: "{n, number} {d, date} {g, select, a {A} other {B}} <b>hi</b>" },
                { n: getCount(), d: props.date, g: user.gender, b: renderBold }
            );
        "#;
        assert!(lint_tsx(src).is_empty());
    }

    #[test]
    fn ignore_tag_skips_tag_check() {
        let src = r#"
            <FormattedMessage
                defaultMessage="Hello <b>world</b>"
                ignoreTag
                values={{ b: "ignored" }}
            />
        "#;
        assert!(lint_tsx(src).is_empty());
    }

    #[test]
    fn select_without_other_ast_fallback_flags_non_strings_only() {
        let src = r#"
            intl.formatMessage(
                { defaultMessage: "{role, select, admin {Admin} user {User}}" },
                { role: "guest" }
            );
            intl.formatMessage(
                { defaultMessage: "{role, select, admin {Admin} user {User}}" },
                { role: true }
            );
            intl.formatMessage(
                { defaultMessage: "{role, select, admin {Admin} user {User}}" },
                { role: new Date() }
            );
            intl.formatMessage(
                { defaultMessage: "{role, select, admin {Admin} user {User}}" },
                { role: dynamicRole }
            );
        "#;
        let diags = lint_tsx(src);
        assert_eq!(diags.len(), 2, "diagnostics: {diags:#?}");
        assert!(diags[0].message.contains("got boolean"));
        assert!(diags[1].message.contains("got Date"));
    }

    #[test]
    fn check_select_literal_values_handles_other_and_unmatched() {
        use super::{SelectConstraint, check_select_literal_values};
        use std::collections::BTreeSet;

        let no_other = SelectConstraint {
            has_other: false,
            explicit_cases: BTreeSet::from(["admin".to_string(), "user".to_string()]),
        };
        let with_other = SelectConstraint {
            has_other: true,
            explicit_cases: BTreeSet::from(["admin".to_string(), "user".to_string()]),
        };

        // All literals covered -> no diagnostic
        assert!(
            check_select_literal_values(
                "role",
                &["admin".to_string(), "user".to_string()],
                std::slice::from_ref(&no_other),
            )
            .is_empty()
        );

        // Single unmatched literal without `other` -> flagged
        let single = check_select_literal_values(
            "role",
            &["admin".to_string(), "guest".to_string()],
            std::slice::from_ref(&no_other),
        );
        assert_eq!(single.len(), 1);
        assert!(single[0].contains("Value \"guest\""));
        assert!(single[0].contains("\"admin\", \"user\""));

        // Multiple unmatched literals without `other` -> flagged
        let multi = check_select_literal_values(
            "role",
            &["guest".to_string(), "owner".to_string()],
            &[no_other],
        );
        assert_eq!(multi.len(), 1);
        assert!(multi[0].contains("Values \"guest\", \"owner\""));

        // With `other` branch -> never flagged
        assert!(
            check_select_literal_values("role", &["admni".to_string()], &[with_other]).is_empty()
        );
    }
}
