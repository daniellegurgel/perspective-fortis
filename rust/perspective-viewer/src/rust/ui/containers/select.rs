// ┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
// ┃ ██████ ██████ ██████       █      █      █      █      █ █▄  ▀███ █       ┃
// ┃ ▄▄▄▄▄█ █▄▄▄▄▄ ▄▄▄▄▄█  ▀▀▀▀▀█▀▀▀▀▀ █ ▀▀▀▀▀█ ████████▌▐███ ███▄  ▀█ █ ▀▀▀▀▀ ┃
// ┃ █▀▀▀▀▀ █▀▀▀▀▀ █▀██▀▀ ▄▄▄▄▄ █ ▄▄▄▄▄█ ▄▄▄▄▄█ ████████▌▐███ █████▄   █ ▄▄▄▄▄ ┃
// ┃ █      ██████ █  ▀█▄       █ ██████      █      ███▌▐███ ███████▄ █       ┃
// ┣━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┫
// ┃ Copyright (c) 2017, the Perspective Authors.                              ┃
// ┃ ╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌ ┃
// ┃ This file is part of the Perspective library, distributed under the terms ┃
// ┃ of the [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0). ┃
// ┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛

use std::borrow::{Borrow, Cow};
use std::fmt::Display;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use yew::prelude::*;

#[derive(Properties)]
pub struct SelectProps<T>
where
    T: Clone + Display + PartialEq + 'static,
{
    pub values: Rc<Vec<SelectItem<T>>>,
    pub selected: T,
    pub on_select: Callback<T>,

    #[prop_or_default]
    pub is_autosize: bool,

    #[prop_or_default]
    pub label: Option<Cow<'static, str>>,

    #[prop_or_default]
    pub id: Option<&'static str>,

    #[prop_or_default]
    pub class: Option<String>,

    #[prop_or_default]
    pub wrapper_class: Option<String>,
}

impl<T> PartialEq for SelectProps<T>
where
    T: Clone + Display + PartialEq + 'static,
{
    fn eq(&self, rhs: &Self) -> bool {
        self.selected == rhs.selected && self.values == rhs.values
    }
}

pub enum SelectMsg {
    SelectedChanged(i32),
    KeyboardInput(bool, i32, String),
}

/// A `<select>` HTML elements, lifted to support parameterization over a set of
/// values of a type `T`.
pub struct Select<T>
where
    T: Clone + Display + PartialEq + 'static,
{
    select_ref: NodeRef,
    selected: T,
}

impl<T> Component for Select<T>
where
    T: Clone + Display + PartialEq + 'static,
{
    type Message = SelectMsg;
    type Properties = SelectProps<T>;

    fn create(_ctx: &Context<Self>) -> Self {
        Self {
            select_ref: NodeRef::default(),
            selected: _ctx.props().selected.clone(),
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            SelectMsg::SelectedChanged(x) => {
                self.selected = find_nth(x, &ctx.props().values).unwrap().clone();
                ctx.props().on_select.emit(self.selected.clone());
                true
            },

            SelectMsg::KeyboardInput(is_shift, idx, code) => {
                if is_shift {
                    if code.as_str() == "ArrowUp" {
                        if let Some(x) = find_nth(idx - 1, &ctx.props().values) {
                            self.selected = x.clone();
                            ctx.props().on_select.emit(self.selected.clone());
                            return true;
                        }
                    } else if code.as_str() == "ArrowDown"
                        && let Some(x) = find_nth(idx + 1, &ctx.props().values)
                    {
                        self.selected = x.clone();
                        ctx.props().on_select.emit(self.selected.clone());
                        return true;
                    }
                }

                false
            },
        }
    }

    fn changed(&mut self, ctx: &Context<Self>, _old: &Self::Properties) -> bool {
        self.selected = ctx.props().selected.clone();
        true
    }

    fn rendered(&mut self, _ctx: &Context<Self>, _first_render: bool) {
        if let Some(elem) = self.select_ref.cast::<web_sys::HtmlSelectElement>() {
            elem.set_value(&format!("{}", self.selected))
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let callback = ctx.link().callback(|event: InputEvent| {
            let value = event
                .target()
                .unwrap()
                .unchecked_into::<web_sys::HtmlSelectElement>()
                .selected_index();
            SelectMsg::SelectedChanged(value)
        });

        let key_callback = ctx.link().callback(|event: KeyboardEvent| {
            event.prevent_default();
            let value = event
                .target()
                .unwrap()
                .unchecked_into::<web_sys::HtmlSelectElement>()
                .selected_index();

            let is_shift = event.shift_key();
            SelectMsg::KeyboardInput(is_shift, value, event.code())
        });

        let class = if let Some(class) = &ctx.props().class {
            format!("noselect {class}")
        } else {
            "noselect".to_owned()
        };

        let is_group_selected = !ctx
            .props()
            .values
            .iter()
            .any(|x| matches!(x, SelectItem::Option(y) if *y == ctx.props().selected));

        let select = html! {
            <select
                id={ctx.props().id}
                {class}
                ref={&self.select_ref}
                oninput={callback}
                onkeydown={key_callback}
            >
                { for ctx.props().values.iter().map(|value| match value {
                        SelectItem::Option(value) => {
                            let selected = *value == ctx.props().selected;
                            html! {
                                <option
                                    key={ format!("{}", value) }
                                    selected={ selected }
                                    value={ format!("{value}") }>
                                    { rotulo_em_portugues(&format!("{}", value)) }
                                </option>
                            }
                        },
                        SelectItem::OptGroup(name, group) => html! {
                            <optgroup
                                key={ name.to_string() }
                                label={ rotulo_em_portugues(name) }>
                                {
                                    for group.iter().map(|value| {
                                        let selected =
                                            *value == ctx.props().selected;

                                        let label = format!("{value}");
                                        let category: &str = name.borrow();
                                        let label = label
                                            .strip_prefix(category)
                                            .unwrap_or(&label)
                                            .trim()
                                            .to_owned();

                                        html! {
                                            <option
                                                key={ format!("{}", value) }
                                                selected={ selected }
                                                value={ format!("{value}") }>
                                                { rotulo_em_portugues(&label) }
                                            </option>
                                        }
                                    })
                                }
                            </optgroup>
                        }
                    }) }
            </select>
        };

        let wrapper_class = match &ctx.props().wrapper_class {
            Some(x) => classes!("dropdown-width-container", x),
            None => classes!("dropdown-width-container"),
        };

        // [perspective-fortis] O `data-value` só mede a largura da caixa (o CSS escreve o texto dele, invisível, para
        // a caixa crescer junto): tem de ser o mesmo texto que aparece, senão a palavra em português sai cortada.
        let value = if ctx.props().is_autosize {
            Some(rotulo_em_portugues(&self.selected.to_string()))
        } else {
            None
        };

        html! {
            if is_group_selected && ctx.props().label.is_some() {
                <label>
                    { rotulo_em_portugues(&ctx.props().label.as_ref().map(|x| x.to_string()).unwrap_or_default()) }
                </label>
                <div class={wrapper_class} data-value={value}>
                    { select }
                    <span class="select-arrow" />
                </div>
            } else {
                <div class={wrapper_class} data-value={value}>
                    { select }
                    <span class="select-arrow" />
                </div>
            }
        }
    }
}

#[derive(Clone, Eq, PartialEq)]
pub enum SelectItem<T> {
    Option(T),
    OptGroup(Cow<'static, str>, Vec<T>),
}

impl<T: Display> SelectItem<T> {
    pub fn name<'a>(&self) -> Cow<'a, str> {
        match self {
            Self::Option(x) => format!("{x}").into(),
            Self::OptGroup(x, _) => x.clone(),
        }
    }
}

fn find_nth<T>(mut count: i32, items: &[SelectItem<T>]) -> Option<&T> {
    for ref item in items.iter() {
        match item {
            SelectItem::Option(_) if count > 0 => {
                count -= 1;
            },
            SelectItem::OptGroup(_, items) if count >= items.len() as i32 => {
                count -= items.len() as i32;
            },
            SelectItem::OptGroup(_, items) => return items.get(count as usize),
            SelectItem::Option(x) => return Some(x),
        }
    }

    None
}

// [perspective-fortis] OS RÓTULOS EM PORTUGUÊS DAS CAIXAS DE ESCOLHA (19/12/2026, Danielle Gurgel — Neurotrading).
//
// Toda caixa de escolha do visualizador passa por este componente: a conta de cada coluna no pivô (sum, avg,
// count…), o jeito de agrupar (Rollup, Flat, Total) e a condição de cada filtro (contains, begins with…). O texto
// que aparecia era o nome interno da opção, em inglês e abreviado. Aqui só o TEXTO MOSTRADO muda: o valor da opção
// (`value`), o que o visualizador grava e o que se manda ao motor continuam os nomes de sempre, então nenhuma
// configuração salva muda.
//
// O que não está no dicionário sai como veio (as fontes, os símbolos, os números).
fn rotulo_em_portugues(texto: &str) -> String {
    if let Some(rotulo) = rotulo_exato(texto) {
        return rotulo.to_owned();
    }

    // Dentro de um grupo de opções ("Média ponderada por", "No menor valor de"), cada opção é só a coluna:
    // "by preco" vira "preco".
    if let Some(coluna) = texto.strip_prefix("by ") {
        return coluna.to_owned();
    }

    // A conta que depende de outra coluna, escolhida, aparece inteira: "weighted mean by preco" vira "Média
    // ponderada por preco"; "min by by preco" (o nome interno já termina em "by"), "No menor valor de preco".
    if let Some((conta, colunas)) = texto.rsplit_once(" by ") {
        if let Some(rotulo) = rotulo_exato(conta) {
            return format!("{rotulo} {colunas}");
        }
    }

    texto.to_owned()
}

fn rotulo_exato(texto: &str) -> Option<&'static str> {
    Some(match texto {
        // As contas (o motor: `str_to_aggtype`, em `perspective-server/cpp/perspective/src/cpp/base.cpp`).
        "sum" => "Soma",
        "abs sum" => "Módulo da soma",
        "sum abs" => "Soma dos módulos",
        "sum not null" => "Soma sem vazios",
        "mul" => "Produto",
        "avg" => "Média",
        "mean" => "Média", // o mesmo cálculo de "avg" (AGGTYPE_MEAN)
        "weighted mean" => "Média ponderada por",
        "count" => "Contagem",
        "distinct count" => "Quantidade de valores diferentes",
        "distinct leaf" => "Valor único, sem subtotal",
        "unique" => "Valor único",
        "any" => "Qualquer um",
        "dominant" => "Mais frequente",
        "first" => "Primeiro",
        "last" => "Último",
        "last by index" => "Último pela ordem",
        "last minus first" => "Último menos primeiro",
        "max" => "Máximo",
        "min" => "Mínimo",
        "high" => "Maior já registrado",
        "low" => "Menor já registrado",
        "high minus low" => "Amplitude",
        "median" => "Mediana",
        "q1" => "Primeiro quartil",
        "q3" => "Terceiro quartil",
        "join" => "Juntar os textos",
        "pct sum parent" => "Percentual do grupo",
        "pct sum total" => "Percentual do total",
        "stddev" => "Desvio padrão",
        "var" => "Variância",
        "gmv" => "Valor bruto",
        "and" => "Todos verdadeiros",
        "or" => "Algum verdadeiro",
        "min by" => "No menor valor de",
        "max by" => "No maior valor de",

        // O jeito de agrupar as linhas e as colunas.
        "Rollup" => "Com subtotais",
        "Flat" => "Sem subtotais",
        "Total" => "Só o total",

        // As condições do filtro.
        "==" => "=",
        "!=" => "≠",
        ">=" => "≥",
        "<=" => "≤",
        "begins with" => "começa com",
        "not begins with" => "não começa com",
        "contains" => "contém",
        "not contains" => "não contém",
        "ends with" => "termina com",
        "not ends with" => "não termina com",
        "matches" => "segue o padrão",
        "not matches" => "não segue o padrão",
        "in" => "está em",
        "not in" => "não está em",
        "is null" => "está vazio",
        "is not null" => "está preenchido",

        _ => return None,
    })
}
