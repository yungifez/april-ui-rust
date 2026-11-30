use laravel::view::minijinja::{Error, State, Value};

/// Keep Laravel's attribute bag and escaping, resolving only April's Tailwind classes.
pub(crate) fn merge(state: &State<'_, '_>, attributes: Value) -> Result<Value, Error> {
    let class = attributes.call_method(state, "get", &[Value::from("class")])?;
    let Some(class) = class.as_str() else {
        return Ok(attributes);
    };
    let class = tw_merge::merge::tw_merge_slice(&[class]);
    let without_class = attributes.call_method(state, "except", &[Value::from("class")])?;
    without_class.call_method(state, "merge", &[Value::from_iter([("class", class)])])
}
