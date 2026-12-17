use leptos::prelude::*;

#[component]
pub fn ConflictPanel(
    description: String,
    choices: Vec<AnyView>,
    failure: Signal<Option<String>>,
    apply_label: String,
    may_apply: Signal<bool>,
    on_apply: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="message warning" role="alert" data-conflict-list="">
            <p>{description}</p>
            {(!choices.is_empty()).then(|| view! { <ul>{choices}</ul> })}
            {move || failure.get().map(|message| view! { <p>{message}</p> })}
            <button type="button" disabled=move || !may_apply.get() on:click=move |_| on_apply.run(())>{apply_label}</button>
        </div>
    }
}

#[component]
pub fn ConflictChoice(
    field: String,
    name: String,
    label: String,
    mine: String,
    theirs: String,
    choice: Signal<Option<bool>>,
    on_choose: Callback<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <li data-field=field>
            <span class="name">{label}</span>
            <label>
                <input type="radio" name=name.clone() value="mine" prop:checked=move || choice.get() == Some(true)
                    on:change=move |_| on_choose.run(true) />
                {mine}
            </label>
            <label>
                <input type="radio" name=name value="theirs" prop:checked=move || choice.get() == Some(false)
                    on:change=move |_| on_choose.run(false) />
                {theirs}
            </label>
            {children()}
        </li>
    }
}

#[component]
pub fn ConflictExplanation(text: String) -> impl IntoView {
    view! { <span class="explanation">{text}</span> }
}

#[component]
pub fn ConflictDetails(label: String, children: Children) -> impl IntoView {
    view! { <details><summary>{label}</summary><ul>{children()}</ul></details> }
}

#[component]
pub fn ConflictDifference(field: String, name: String, mine: String, theirs: String) -> impl IntoView {
    view! {
        <li data-field=field>
            <span class="name">{name}</span>
            <span data-side="mine">{mine}</span>
            <span data-side="theirs">{theirs}</span>
        </li>
    }
}
