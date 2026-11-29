#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn web_start() { spiral_main(); }
#[cfg(not(target_arch = "wasm32"))]
pub struct FakeNode {
    pub tag: String,
    pub text: std::cell::RefCell<String>,
    pub value: std::cell::RefCell<String>,
    pub attrs: std::cell::RefCell<Vec<(String, String)>>,
    pub kids: std::cell::RefCell<Vec<std::rc::Rc<FakeNode>>>,
    pub parent: std::cell::RefCell<std::rc::Weak<FakeNode>>,
    pub listeners: std::cell::RefCell<Vec<(String, std::rc::Rc<dyn Fn(DomEvent)>)>>,
}
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Default)]
pub struct DomEvent { pub value: String, pub checked: bool, pub key: String, pub shift: bool, pub ctrl: bool, pub alt: bool }
#[cfg(not(target_arch = "wasm32"))]
pub type DomNode = Option<std::rc::Rc<FakeNode>>;
#[cfg(target_arch = "wasm32")]
pub type DomNode = Option<web_sys::Node>;
#[cfg(target_arch = "wasm32")]
pub type DomEvent = web_sys::Event;
pub type DomTable = std::rc::Rc<std::cell::RefCell<Vec<DomNode>>>;
fn dom_slot(id: i32) -> usize { if id >= 0 { (id as usize) * 2 } else { ((-(id as i64)) as usize) * 2 - 1 } }
pub fn dom_table_new(root: DomNode) -> DomTable { std::rc::Rc::new(std::cell::RefCell::new(vec![root])) }
pub fn dom_table_get(t: &DomTable, id: i32) -> DomNode { t.borrow().get(dom_slot(id)).cloned().flatten() }
pub fn dom_table_put(t: &DomTable, id: i32, node: DomNode) { let i = dom_slot(id); let mut v = t.borrow_mut(); if v.len() <= i { v.resize(i + 1, None) } v[i] = node }
#[cfg(not(target_arch = "wasm32"))]
thread_local! { static DOM_CREATES: std::cell::Cell<i32> = std::cell::Cell::new(0) }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_creates_reset() { DOM_CREATES.with(|c| c.set(0)) }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_creates() -> i32 { DOM_CREATES.with(|c| c.get()) }
#[cfg(not(target_arch = "wasm32"))]
fn fake(tag: &str, text: &str) -> DomNode { DOM_CREATES.with(|c| c.set(c.get() + 1)); Some(std::rc::Rc::new(FakeNode { tag: tag.to_string(), text: std::cell::RefCell::new(text.to_string()), value: Default::default(), attrs: Default::default(), kids: Default::default(), parent: Default::default(), listeners: Default::default() })) }
#[cfg(not(target_arch = "wasm32"))]
fn detach(c: &std::rc::Rc<FakeNode>) { let p = c.parent.borrow().upgrade(); if let Some(p) = p { p.kids.borrow_mut().retain(|k| !std::rc::Rc::ptr_eq(k, c)) } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_element(tag: &str) -> DomNode { fake(tag, "") }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_text_node(text: &str) -> DomNode { fake("", text) }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_append(p: &DomNode, c: &DomNode) { if let (Some(p), Some(c)) = (p, c) { detach(c); p.kids.borrow_mut().push(c.clone()); *c.parent.borrow_mut() = std::rc::Rc::downgrade(p) } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_insert_before(p: &DomNode, c: &DomNode, b: &DomNode) { if let (Some(p), Some(c)) = (p, c) { detach(c); let at = b.as_ref().and_then(|b| p.kids.borrow().iter().position(|k| std::rc::Rc::ptr_eq(k, b))); let mut kids = p.kids.borrow_mut(); match at { Some(i) => kids.insert(i, c.clone()), None => kids.push(c.clone()) } drop(kids); *c.parent.borrow_mut() = std::rc::Rc::downgrade(p) } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_remove(n: &DomNode) { if let Some(n) = n { detach(n); *n.parent.borrow_mut() = std::rc::Weak::new() } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_set_text(n: &DomNode, s: &str) { if let Some(n) = n { *n.text.borrow_mut() = s.to_string() } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_set_attr(n: &DomNode, k: &str, v: &str) { if let Some(n) = n { let mut a = n.attrs.borrow_mut(); match a.iter_mut().find(|(x, _)| x == k) { Some(e) => e.1 = v.to_string(), None => a.push((k.to_string(), v.to_string())) } } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_remove_attr(n: &DomNode, k: &str) { if let Some(n) = n { n.attrs.borrow_mut().retain(|(x, _)| x != k) } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_attr(n: &DomNode, k: &str) -> std::rc::Rc<str> { n.as_ref().and_then(|n| n.attrs.borrow().iter().find(|(x, _)| x == k).map(|(_, v)| v.clone())).unwrap_or_default().into() }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_set_value(n: &DomNode, v: &str) { if let Some(n) = n { *n.value.borrow_mut() = v.to_string() } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_value(n: &DomNode) -> std::rc::Rc<str> { n.as_ref().map(|n| n.value.borrow().clone()).unwrap_or_default().into() }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_child_at(p: &DomNode, i: i32) -> DomNode { p.as_ref().and_then(|p| p.kids.borrow().get(i as usize).cloned()) }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_child_keyed(p: &DomNode, key: &str) -> DomNode { p.as_ref().and_then(|p| p.kids.borrow().iter().find(|k| k.attrs.borrow().iter().any(|(x, v)| x == "data-key" && v == key)).cloned()) }
#[cfg(not(target_arch = "wasm32"))]
fn deep(n: &std::rc::Rc<FakeNode>) -> std::rc::Rc<FakeNode> { let c = std::rc::Rc::new(FakeNode { tag: n.tag.clone(), text: std::cell::RefCell::new(n.text.borrow().clone()), value: std::cell::RefCell::new(n.value.borrow().clone()), attrs: std::cell::RefCell::new(n.attrs.borrow().clone()), kids: Default::default(), parent: Default::default(), listeners: Default::default() }); let kids: Vec<std::rc::Rc<FakeNode>> = n.kids.borrow().iter().map(deep).collect(); for k in kids { *k.parent.borrow_mut() = std::rc::Rc::downgrade(&c); c.kids.borrow_mut().push(k) } c }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_clone(n: &DomNode) -> DomNode { n.as_ref().map(deep) }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_tag(n: &DomNode) -> std::rc::Rc<str> { n.as_ref().map(|n| n.tag.clone()).unwrap_or_default().into() }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_text(n: &DomNode) -> std::rc::Rc<str> { n.as_ref().map(|n| n.text.borrow().clone()).unwrap_or_default().into() }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_same(a: &DomNode, b: &DomNode) -> bool { match (a, b) { (Some(a), Some(b)) => std::rc::Rc::ptr_eq(a, b), (None, None) => true, _ => false } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_listen(n: &DomNode, name: &str, h: std::rc::Rc<dyn Fn(DomEvent)>) { if let Some(n) = n { n.listeners.borrow_mut().push((name.to_string(), h)) } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_dispatch(n: &DomNode, name: &str, e: DomEvent) { let hs: Vec<std::rc::Rc<dyn Fn(DomEvent)>> = n.as_ref().map(|n| n.listeners.borrow().iter().filter(|(x, _)| x == name).map(|(_, h)| h.clone()).collect()).unwrap_or_default(); for h in hs { h(e.clone()) } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_kid_count(n: &DomNode) -> i32 { n.as_ref().map(|n| n.kids.borrow().len() as i32).unwrap_or(0) }
#[cfg(not(target_arch = "wasm32"))]
pub fn event_value(e: &DomEvent) -> std::rc::Rc<str> { e.value.clone().into() }
#[cfg(not(target_arch = "wasm32"))]
pub fn event_change(e: &DomEvent) -> std::rc::Rc<str> { format!("{}:{}", if e.checked { "1" } else { "0" }, e.value).into() }
#[cfg(not(target_arch = "wasm32"))]
pub fn event_key(e: &DomEvent) -> std::rc::Rc<str> { format!("{}{}{}:{}", if e.shift { "1" } else { "0" }, if e.ctrl { "1" } else { "0" }, if e.alt { "1" } else { "0" }, e.key).into() }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_typed(value: &str) -> DomEvent { DomEvent { value: value.to_string(), ..Default::default() } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_keyed(key: &str) -> DomEvent { DomEvent { key: key.to_string(), ..Default::default() } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_click(n: &DomNode) { dom_dispatch(n, "click", DomEvent::default()) }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_type(n: &DomNode, v: &str) { dom_set_value(n, v); dom_dispatch(n, "input", dom_typed(v)) }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_choose(n: &DomNode, v: &str) { dom_set_value(n, v); dom_dispatch(n, "change", dom_typed(v)) }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_press(n: &DomNode, k: &str) { dom_dispatch(n, "keyup", dom_keyed(k)) }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_row_text(n: &DomNode, i: i32) -> std::rc::Rc<str> { dom_text(&dom_child_at(&dom_child_at(&dom_child_at(n, i), 0), 0)) }
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
fn document() -> web_sys::Document { web_sys::window().expect("window").document().expect("document") }
#[cfg(target_arch = "wasm32")]
pub fn dom_element(tag: &str) -> DomNode { document().create_element(tag).ok().map(Into::into) }
#[cfg(target_arch = "wasm32")]
pub fn dom_text_node(text: &str) -> DomNode { Some(document().create_text_node(text).into()) }
#[cfg(target_arch = "wasm32")]
pub fn dom_append(p: &DomNode, c: &DomNode) { if let (Some(p), Some(c)) = (p, c) { let _ = p.append_child(c); } }
#[cfg(target_arch = "wasm32")]
pub fn dom_insert_before(p: &DomNode, c: &DomNode, b: &DomNode) { if let (Some(p), Some(c)) = (p, c) { let _ = p.insert_before(c, b.as_ref()); } }
#[cfg(target_arch = "wasm32")]
pub fn dom_remove(n: &DomNode) { if let Some(e) = n.as_ref().and_then(|n| n.dyn_ref::<web_sys::Element>()) { e.remove() } else if let Some(n) = n { if let Some(p) = n.parent_node() { let _ = p.remove_child(n); } } }
#[cfg(target_arch = "wasm32")]
pub fn dom_set_text(n: &DomNode, s: &str) { if let Some(n) = n { n.set_text_content(Some(s)) } }
#[cfg(target_arch = "wasm32")]
pub fn dom_set_attr(n: &DomNode, k: &str, v: &str) { if let Some(e) = n.as_ref().and_then(|n| n.dyn_ref::<web_sys::Element>()) { let _ = e.set_attribute(k, v); } }
#[cfg(target_arch = "wasm32")]
pub fn dom_remove_attr(n: &DomNode, k: &str) { if let Some(e) = n.as_ref().and_then(|n| n.dyn_ref::<web_sys::Element>()) { let _ = e.remove_attribute(k); } }
#[cfg(target_arch = "wasm32")]
pub fn dom_attr(n: &DomNode, k: &str) -> std::rc::Rc<str> { n.as_ref().and_then(|n| n.dyn_ref::<web_sys::Element>()).and_then(|e| e.get_attribute(k)).unwrap_or_default().into() }
#[cfg(target_arch = "wasm32")]
pub fn dom_set_value(n: &DomNode, v: &str) { if let Some(i) = n.as_ref().and_then(|n| n.dyn_ref::<web_sys::HtmlInputElement>()) { i.set_value(v) } else if let Some(s) = n.as_ref().and_then(|n| n.dyn_ref::<web_sys::HtmlSelectElement>()) { s.set_value(v) } else if let Some(t) = n.as_ref().and_then(|n| n.dyn_ref::<web_sys::HtmlTextAreaElement>()) { t.set_value(v) } }
#[cfg(target_arch = "wasm32")]
pub fn dom_child_at(p: &DomNode, i: i32) -> DomNode { p.as_ref().and_then(|p| p.child_nodes().item(i as u32)) }
#[cfg(target_arch = "wasm32")]
pub fn dom_child_keyed(p: &DomNode, key: &str) -> DomNode { let kids = p.as_ref()?.child_nodes(); (0..kids.length()).filter_map(|i| kids.item(i)).find(|k| k.dyn_ref::<web_sys::Element>().and_then(|e| e.get_attribute("data-key")).as_deref() == Some(key)) }
#[cfg(target_arch = "wasm32")]
pub fn dom_clone(n: &DomNode) -> DomNode { n.as_ref().and_then(|n| n.clone_node_with_deep(true).ok()) }
#[cfg(target_arch = "wasm32")]
pub fn dom_tag(n: &DomNode) -> std::rc::Rc<str> { n.as_ref().and_then(|n| n.dyn_ref::<web_sys::Element>()).map(|e| e.tag_name().to_lowercase()).unwrap_or_default().into() }
#[cfg(target_arch = "wasm32")]
pub fn dom_text(n: &DomNode) -> std::rc::Rc<str> { n.as_ref().and_then(|n| n.text_content()).unwrap_or_default().into() }
#[cfg(target_arch = "wasm32")]
pub fn dom_same(a: &DomNode, b: &DomNode) -> bool { match (a, b) { (Some(a), Some(b)) => a.is_same_node(Some(b)), (None, None) => true, _ => false } }
#[cfg(target_arch = "wasm32")]
pub fn dom_listen(n: &DomNode, name: &str, h: std::rc::Rc<dyn Fn(DomEvent)>) { if let Some(n) = n { let cb = wasm_bindgen::closure::Closure::<dyn Fn(web_sys::Event)>::new(move |e: web_sys::Event| h(e)); let _ = n.add_event_listener_with_callback(name, cb.as_ref().unchecked_ref()); cb.forget() } }
#[cfg(target_arch = "wasm32")]
fn event_input(e: &DomEvent) -> Option<web_sys::HtmlInputElement> { e.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) }
#[cfg(target_arch = "wasm32")]
pub fn event_value(e: &DomEvent) -> std::rc::Rc<str> { event_input(e).map(|i| i.value()).unwrap_or_default().into() }
#[cfg(target_arch = "wasm32")]
pub fn event_change(e: &DomEvent) -> std::rc::Rc<str> { let i = event_input(e); format!("{}:{}", if i.as_ref().map(|i| i.checked()).unwrap_or(false) { "1" } else { "0" }, i.map(|i| i.value()).unwrap_or_default()).into() }
#[cfg(target_arch = "wasm32")]
pub fn event_key(e: &DomEvent) -> std::rc::Rc<str> { match e.dyn_ref::<web_sys::KeyboardEvent>() { Some(k) => format!("{}{}{}:{}", if k.shift_key() { "1" } else { "0" }, if k.ctrl_key() { "1" } else { "0" }, if k.alt_key() { "1" } else { "0" }, k.key()).into(), None => std::rc::Rc::from("000:") } }
#[cfg(not(target_arch = "wasm32"))]
pub fn dom_body() -> DomNode { fake("body", "") }
#[cfg(target_arch = "wasm32")]
pub fn dom_body() -> DomNode { document().body().map(Into::into) }
fn string_concat(parts: &[&str]) -> Rc<str> {
    let mut joined = Rc::<[u8]>::new_uninit_slice(parts.iter().map(|part| part.len()).sum());
    let bytes = Rc::get_mut(&mut joined).unwrap().as_mut_ptr() as *mut u8;
    let mut at = 0;
    for part in parts {
        unsafe { std::ptr::copy_nonoverlapping(part.as_ptr(), bytes.add(at), part.len()) };
        at += part.len();
    }
    unsafe { Rc::from_raw(Rc::into_raw(joined.assume_init()) as *const str) }
}
pub struct Mut0 { pub l0: Rc<str> }
#[derive(Clone)]
enum US0 {
    US0_Some(i32),
    US0_None,
}
#[derive(Clone)]
enum UH1 {
    UH1_Nil,
    UH1_Cons(i32, Rc<UH1>),
}
#[derive(Clone)]
enum UH0 {
    UH0_Nil,
    UH0_Cons(Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> Rc<UH1>>, Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)>, Rc<UH0>),
}
#[derive(Clone)]
enum UH2 {
    UH2_Nil,
    UH2_Cons(Rc<UH1>, Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)>, Rc<UH2>),
}
#[derive(Clone)]
enum UH3 {
    UH3_Nil,
    UH3_Cons(i32, Rc<UH1>, Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)>, Rc<UH3>),
}
#[derive(Clone)]
enum UH4 {
    UH4_Nil,
    UH4_Cons(i32, i32, Rc<UH4>),
}
pub struct Mut1 { pub l0: i32 }
#[derive(Clone)]
enum UH6 {
    UH6_Create(i32, Rc<str>),
    UH6_CreateText(i32, Rc<str>),
    UH6_SetAttr(i32, Rc<str>, Rc<str>),
    UH6_Append(i32, i32),
    UH6_SetText(i32, Rc<str>),
    UH6_Listen(i32, i32),
    UH6_SetValue(i32, Rc<str>),
    UH6_ListenInput(i32, i32),
    UH6_ListenChange(i32, i32),
    UH6_ListenKey(i32, i32),
    UH6_Remove(i32),
    UH6_InsertBefore(i32, i32, i32),
    UH6_ClaimElement(i32, i32, i32, Rc<str>),
    UH6_ClaimText(i32, i32, i32, Rc<str>),
    UH6_ClaimKeyed(i32, Rc<str>, i32, Rc<str>),
    UH6_DefineTemplate(i32, Rc<UH5>),
    UH6_CloneTemplate(i32, i32, i32),
    UH6_RemoveAttr(i32, Rc<str>),
}
#[derive(Clone)]
enum UH5 {
    UH5_Nil,
    UH5_Cons(Rc<UH6>, Rc<UH5>),
}
#[derive(Clone)]
enum US1 {
    US1_ToText,
    US1_ToValue,
    US1_ToAttr(Rc<str>),
    US1_ToFlag(Rc<str>),
}
#[derive(Clone)]
enum UH7 {
    UH7_Nil,
    UH7_Cons(i32, Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> Rc<str>>, Rc<str>, US1, Rc<UH7>),
}
#[derive(Clone)]
enum UH8 {
    UH8_Nil,
    UH8_Cons(i32, Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> (i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>)>, Rc<UH8>),
}
#[derive(Clone)]
enum UH9 {
    UH9_Nil,
    UH9_Cons(i32, Rc<dyn Fn(Rc<str>) -> Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> (i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>)>>, Rc<UH9>),
}
#[derive(Clone)]
enum UH12 {
    UH12_Nil,
    UH12_Cons(Rc<str>, i32, i32, Rc<UH12>),
}
#[derive(Clone)]
enum UH13 {
    UH13_Nil,
    UH13_Cons(Rc<str>, i32, Rc<UH13>),
}
#[derive(Clone)]
enum UH11 {
    UH11_Keyed(i32, Rc<UH12>, Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> Rc<dyn Fn(Rc<UH12>) -> Rc<dyn Fn(i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH13>) -> (Rc<UH12>, i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH13>, Rc<UH10>, Rc<UH12>)>>>),
}
#[derive(Clone)]
enum UH10 {
    UH10_Nil,
    UH10_Cons(Rc<UH11>, Rc<UH10>),
}
impl Default for US0 {
    fn default() -> Self {
        US0::US0_Some(<i32>::default())
    }
}
impl Default for UH0 {
    fn default() -> Self {
        UH0::UH0_Nil
    }
}
impl Default for UH2 {
    fn default() -> Self {
        UH2::UH2_Nil
    }
}
impl Default for UH3 {
    fn default() -> Self {
        UH3::UH3_Nil
    }
}
impl Default for UH4 {
    fn default() -> Self {
        UH4::UH4_Nil
    }
}
impl Default for UH5 {
    fn default() -> Self {
        UH5::UH5_Nil
    }
}
impl Default for UH7 {
    fn default() -> Self {
        UH7::UH7_Nil
    }
}
impl Default for UH8 {
    fn default() -> Self {
        UH8::UH8_Nil
    }
}
impl Default for UH9 {
    fn default() -> Self {
        UH9::UH9_Nil
    }
}
impl Default for UH13 {
    fn default() -> Self {
        UH13::UH13_Nil
    }
}
impl Default for UH10 {
    fn default() -> Self {
        UH10::UH10_Nil
    }
}
fn method1(mut v0: &Rc<RefCell<Mut0>>, mut x_v1: Rc<str>) -> () {
    let s_v2: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s_v2, &*x_v1]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_0(mut x_v0: i32) -> Rc<str> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let result_v2: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x_v0));
    method1(&result_v2, s_v3);
    let v4: Rc<str> = result_v2.borrow().l0.clone();
    v4
}
fn method2(mut v0: &Rc<RefCell<Mut1>>) -> bool {
    let mut v1: i32 = v0.borrow().l0;
    let v2: bool = v1 < 1i32;
    v2
}
fn closure0() -> Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> Rc<UH1>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> Rc<UH1>> = Rc::new(move |mut v0: i32, mut v1: Rc<str>, mut v2: US0, mut v3: i32, mut v4: i32| -> Rc<UH1> {
        let v5: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
        Rc::new(UH1::UH1_Cons(0i32, v5))
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure1() -> Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)> = Rc::new(move |mut v0: i32, mut v1: Rc<str>, mut v2: US0, mut v3: i32, mut v4: i32| -> (i32, Rc<str>, US0, i32, i32) {
        let v5: US0 = US0::US0_None;
        (v0, v1, v5, v3, v4)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure2() -> Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)> = Rc::new(move |mut v0: i32, mut v1: Rc<str>, mut v2: US0, mut v3: i32, mut v4: i32| -> (i32, Rc<str>, US0, i32, i32) {
        let v5: i32 = v4.wrapping_add(1i32);
        (v0, v1, v2, v3, v5)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure3() -> Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> Rc<str>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> Rc<str>> = Rc::new(move |mut v0: i32, mut v1: Rc<str>, mut v2: US0, mut v3: i32, mut v4: i32, mut v5: Rc<UH0>, mut v6: Rc<UH2>, mut v7: Rc<UH3>, mut v8: Rc<UH4>| -> Rc<str> {
        format_real_0(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure5(mut v0: i32, mut v1: i32) -> Rc<dyn Fn(Rc<UH1>) -> US0> {
    Rc::new(move |mut v2: Rc<UH1>| -> US0 {
        match Rc::unwrap_or_clone(v2) {
            UH1::UH1_Cons(v4, v5) => {
                let v4: i32 = v4;
                let v5: Rc<UH1> = v5;
                let mut v6: bool = v4 == v0;
                if v6 {
                    US0::US0_Some(v1)
                } else {
                    let mut v8: i32 = v1.wrapping_add(1i32);
                    let mut v9: Rc<dyn Fn(Rc<UH1>) -> US0> = method4(v0, v8);
                    v9(v5)
                }
            }
            UH1::UH1_Nil => {
                US0::US0_None
            }
        }
    })
}
fn method4(mut v0: i32, mut v1: i32) -> Rc<dyn Fn(Rc<UH1>) -> US0> {
    closure5(v0, v1)
}
fn clear_3(mut id_v0: i32, mut v1: i32, mut v2: Rc<str>, mut v3: US0, mut v4: i32, mut v5: i32, mut v6: Rc<UH0>) -> (i32, Rc<str>, US0, i32, i32) {
    loop {
        match &*v6 {
            UH0::UH0_Cons(v7, v8, rows_v9) => {
                let mut v7: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> Rc<UH1>> = v7.clone();
                let mut v8: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)> = v8.clone();
                let rows_v9: Rc<UH0> = rows_v9.clone();
                let v10: Rc<UH1> = v7(v1, v2.clone(), v3.clone(), v4, v5);
                let i_v11: i32 = 0i32;
                let mut v12: Rc<dyn Fn(Rc<UH1>) -> US0> = method4(id_v0, i_v11);
                let body_v13: US0 = v12(v10);
                let v14: bool = match body_v13 {
                    US0::US0_None => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                let v15: bool = v14 != true;
                let (mut x_v21, mut x_v22, mut x_v23, mut x_v24, mut x_v25): (i32, Rc<str>, US0, i32, i32) = if v15 {
                    let (mut v16, mut v17, mut v18, mut v19, mut v20): (i32, Rc<str>, US0, i32, i32) = v8(v1, v2, v3, v4, v5);
                    (v16, v17, v18, v19, v20)
                } else {
                    (v1, v2, v3, v4, v5)
                };
                (v1, v2, v3, v4, v5, v6) = (x_v21, x_v22, x_v23, x_v24, x_v25, rows_v9);
                continue;
            }
            _ => {
                let (mut v31, mut v32, mut v33, mut v34, mut v35): (i32, Rc<str>, US0, i32, i32) = match Rc::unwrap_or_clone(v6) {
                    UH0::UH0_Nil => {
                        (v1, v2, v3, v4, v5)
                    }
                    _ => unreachable!(),
                };
                return (v31, v32, v33, v34, v35);
            }
        }
    }
}
fn method5(mut v0: Rc<UH3>, mut s_v1: Rc<UH2>) -> Rc<UH2> {
    match Rc::unwrap_or_clone(v0) {
        UH3::UH3_Cons(_, v3, v4, v5) => {
            let v3: Rc<UH1> = v3;
            let v4: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)> = v4;
            let v5: Rc<UH3> = v5;
            let mut v6: Rc<UH2> = method5(v5, s_v1);
            Rc::new(UH2::UH2_Cons(v3, v4, v6))
        }
        UH3::UH3_Nil => {
            s_v1
        }
    }
}
fn method6(mut v0: Rc<UH2>, mut s_v1: Rc<UH2>) -> Rc<UH2> {
    match Rc::unwrap_or_clone(v0) {
        UH2::UH2_Cons(v2, v3, v4) => {
            let v2: Rc<UH1> = v2;
            let v3: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)> = v3;
            let v4: Rc<UH2> = v4;
            let v5: Rc<UH2> = method6(v4, s_v1);
            Rc::new(UH2::UH2_Cons(v2, v3, v5))
        }
        UH2::UH2_Nil => {
            s_v1
        }
    }
}
fn run_reactions_7(mut id_v0: i32, mut v1: i32, mut v2: Rc<str>, mut v3: US0, mut v4: i32, mut v5: i32, mut v6: Rc<UH2>) -> (i32, Rc<str>, US0, i32, i32) {
    loop {
        match &*v6 {
            UH2::UH2_Cons(v7, v8, rows_v9) => {
                let mut v7: Rc<UH1> = v7.clone();
                let mut v8: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)> = v8.clone();
                let rows_v9: Rc<UH2> = rows_v9.clone();
                let i_v10: i32 = 0i32;
                let mut v11: Rc<dyn Fn(Rc<UH1>) -> US0> = method4(id_v0, i_v10);
                let body_v12: US0 = v11(v7);
                let mut v13: bool = match body_v12 {
                    US0::US0_None => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                let v14: bool = v13 != true;
                let (mut x_v20, mut x_v21, mut x_v22, mut x_v23, mut x_v24): (i32, Rc<str>, US0, i32, i32) = if v14 {
                    let (mut v15, mut v16, mut v17, mut v18, mut v19): (i32, Rc<str>, US0, i32, i32) = v8(v1, v2, v3, v4, v5);
                    (v15, v16, v17, v18, v19)
                } else {
                    (v1, v2, v3, v4, v5)
                };
                (v1, v2, v3, v4, v5, v6) = (x_v20, x_v21, x_v22, x_v23, x_v24, rows_v9);
                continue;
            }
            _ => {
                let (mut v30, mut v31, mut v32, mut v33, mut v34): (i32, Rc<str>, US0, i32, i32) = match Rc::unwrap_or_clone(v6) {
                    UH2::UH2_Nil => {
                        (v1, v2, v3, v4, v5)
                    }
                    _ => unreachable!(),
                };
                return (v30, v31, v32, v33, v34);
            }
        }
    }
}
fn closure4() -> Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> (i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>)> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> (i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>)> = Rc::new(move |mut v0: i32, mut v1: Rc<str>, mut v2: US0, mut v3: i32, mut v4: i32, mut v5: Rc<UH0>, mut v6: Rc<UH2>, mut v7: Rc<UH3>, mut v8: Rc<UH4>| -> (i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) {
        let mut v9: i32 = v0.wrapping_add(1i32);
        let v10: bool = v0 == v9;
        if v10 {
            (v0, v1, v2, v3, v4, v5, v6, v7, v8)
        } else {
            let mut v11: i32 = 0i32;
            let mut v12: i32 = 0i32;
            let (mut v13, mut v14, mut v15, mut v16, mut v17): (i32, Rc<str>, US0, i32, i32) = clear_3(v12, v9, v1, v2, v3, v4, v5.clone());
            let v18: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
            let v19: Rc<UH2> = method5(v7.clone(), v18);
            let v20: Rc<UH2> = method6(v6.clone(), v19);
            let (mut v21, mut v22, mut v23, mut v24, mut v25): (i32, Rc<str>, US0, i32, i32) = run_reactions_7(v11, v13, v14, v15, v16, v17, v20);
            (v21, v22, v23, v24, v25, v5, v6, v7, v8)
        }
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method8(mut v0: Rc<UH8>, mut v1: i32, mut v2: Rc<str>, mut v3: US0, mut v4: i32, mut v5: i32, mut v6: Rc<UH0>, mut v7: Rc<UH2>, mut v8: Rc<UH3>, mut v9: Rc<UH4>) -> (i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH8::UH8_Cons(v10, v11, v12) => {
                let v10: i32 = v10;
                let mut v11: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> (i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>)> = v11;
                let mut v12: Rc<UH8> = v12;
                let mut v13: bool = v10 == 0i32;
                let (mut s_v23, mut s_v24, mut s_v25, mut s_v26, mut s_v27, mut s_v28, mut s_v29, mut s_v30, mut s_v31): (i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) = if v13 {
                    v11(v1, v2, v3, v4, v5, v6, v7, v8, v9)
                } else {
                    (v1, v2, v3, v4, v5, v6, v7, v8, v9)
                };
                (v0, v1, v2, v3, v4, v5, v6, v7, v8, v9) = (v12, s_v23, s_v24, s_v25, s_v26, s_v27, s_v28, s_v29, s_v30, s_v31);
                continue;
            }
            UH8::UH8_Nil => {
                return (v1, v2, v3, v4, v5, v6, v7, v8, v9);
            }
        }
    }
}
fn method10(mut v0: i32, mut v1: Rc<UH12>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH12::UH12_Cons(_, v4, v5, v6) => {
                let v4: i32 = v4;
                let v5: i32 = v5;
                let mut v6: Rc<UH12> = v6;
                let s_v10: bool = if v2 {
                    true
                } else {
                    let mut v7: bool = v0 >= v4;
                    if v7 {
                        let mut v8: bool = v0 < v5;
                        v8
                    } else {
                        false
                    }
                };
                (v1, v2) = (v6, s_v10);
                continue;
            }
            UH12::UH12_Nil => {
                return v2;
            }
        }
    }
}
fn method11(mut v0: Rc<UH10>, mut v1: Rc<UH10>) -> Rc<UH10> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH10::UH10_Cons(v2, v3) => {
                let v2: Rc<UH11> = v2;
                let v3: Rc<UH10> = v3;
                let s_v4: Rc<UH10> = Rc::new(UH10::UH10_Cons(v2, v1));
                (v0, v1) = (v3, s_v4);
                continue;
            }
            UH10::UH10_Nil => {
                return v1;
            }
        }
    }
}
fn method12(mut v0: Rc<UH12>, mut s_v1: Rc<UH12>) -> Rc<UH12> {
    match Rc::unwrap_or_clone(v0) {
        UH12::UH12_Cons(v2, v3, v4, v5) => {
            let v2: Rc<str> = v2;
            let v3: i32 = v3;
            let v4: i32 = v4;
            let v5: Rc<UH12> = v5;
            let mut v6: Rc<UH12> = method12(v5, s_v1);
            Rc::new(UH12::UH12_Cons(v2, v3, v4, v6))
        }
        UH12::UH12_Nil => {
            s_v1
        }
    }
}
fn method9(mut v0: i32, mut v1: Rc<str>, mut v2: US0, mut v3: i32, mut v4: i32, mut v5: Rc<UH0>, mut v6: Rc<UH2>, mut v7: Rc<UH3>, mut v8: Rc<UH4>, mut v9: Rc<UH10>, mut v10: Rc<UH10>, mut v11: i32, mut v12: Rc<UH5>, mut v13: Rc<UH7>, mut v14: Rc<UH8>, mut v15: Rc<UH9>, mut v16: Rc<UH13>, mut v17: Rc<UH12>) -> (Rc<UH10>, i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH13>, Rc<UH12>) {
    loop {
        match Rc::unwrap_or_clone(v9) {
            UH10::UH10_Cons(v18, v19) => {
                let v18: Rc<UH11> = v18;
                let v19: Rc<UH10> = v19;
                let (mut s_v48, mut s_v49, mut s_v50, mut s_v51, mut s_v52, mut s_v53, mut s_v54, mut s_v55): (Rc<UH10>, i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH13>, Rc<UH12>) = match Rc::unwrap_or_clone(v18) {
                    UH11::UH11_Keyed(v20, v21, v22) => {
                        let v20: i32 = v20;
                        let v21: Rc<UH12> = v21;
                        let mut v22: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> Rc<dyn Fn(Rc<UH12>) -> Rc<dyn Fn(i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH13>) -> (Rc<UH12>, i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH13>, Rc<UH10>, Rc<UH12>)>>> = v22;
                        let s_v23: bool = false;
                        let mut v24: bool = method10(v20, v17.clone(), s_v23);
                        if v24 {
                            (v10, v11, v12, v13, v14, v15, v16, v17)
                        } else {
                            let mut v25: Rc<dyn Fn(Rc<UH12>) -> Rc<dyn Fn(i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH13>) -> (Rc<UH12>, i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH13>, Rc<UH10>, Rc<UH12>)>> = v22(v0, v1.clone(), v2.clone(), v3, v4, v5.clone(), v6.clone(), v7.clone(), v8.clone());
                            let mut v26: Rc<dyn Fn(i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH13>) -> (Rc<UH12>, i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH13>, Rc<UH10>, Rc<UH12>)> = v25(v21);
                            let (mut v27, mut v28, mut v29, mut v30, mut v31, mut v32, mut v33, mut v34, mut s_v35): (Rc<UH12>, i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH13>, Rc<UH10>, Rc<UH12>) = v26(v11, v12, v13, v14, v15, v16);
                            let v36: Rc<UH11> = Rc::new(UH11::UH11_Keyed(v20, v27, v22));
                            let s_v37: Rc<UH10> = Rc::new(UH10::UH10_Cons(v36, v10));
                            let v38: Rc<UH10> = method11(v34, s_v37);
                            let v39: Rc<UH12> = method12(v17, s_v35);
                            (v38, v28, v29, v30, v31, v32, v33, v39)
                        }
                    }
                };
                (v9, v10, v11, v12, v13, v14, v15, v16, v17) = (v19, s_v48, s_v49, s_v50, s_v51, s_v52, s_v53, s_v54, s_v55);
                continue;
            }
            UH10::UH10_Nil => {
                return (v10, v11, v12, v13, v14, v15, v16, v17);
            }
        }
    }
}
fn method13(mut v0: i32, mut v1: Rc<str>, mut v2: US0, mut v3: i32, mut v4: i32, mut v5: Rc<UH0>, mut v6: Rc<UH2>, mut v7: Rc<UH3>, mut v8: Rc<UH4>, mut v9: Rc<UH7>, mut v10: Rc<UH5>, mut v11: Rc<UH7>) -> (Rc<UH5>, Rc<UH7>) {
    loop {
        match Rc::unwrap_or_clone(v9) {
            UH7::UH7_Cons(v12, v13, v14, v15, v16) => {
                let mut v12: i32 = v12;
                let mut v13: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> Rc<str>> = v13;
                let v14: Rc<str> = v14;
                let v15: US1 = v15;
                let v16: Rc<UH7> = v16;
                let now_v17: Rc<str> = v13(v0, v1.clone(), v2.clone(), v3, v4, v5.clone(), v6.clone(), v7.clone(), v8.clone());
                let v18: bool = &*now_v17 == &*v14;
                let (mut s_v36, mut s_v37): (Rc<UH5>, Rc<UH7>) = if v18 {
                    let v19: Rc<UH7> = Rc::new(UH7::UH7_Cons(v12, v13, v14, v15, v11));
                    (v10, v19)
                } else {
                    let v33: Rc<UH6> = match &v15 {
                        US1::US1_ToAttr(name_v22) => {
                            let name_v22: Rc<str> = name_v22.clone();
                            Rc::new(UH6::UH6_SetAttr(v12, name_v22, now_v17.clone()))
                        }
                        US1::US1_ToFlag(name_v24) => {
                            let name_v24: Rc<str> = name_v24.clone();
                            let mut v25: bool = &*now_v17 == "1";
                            if v25 {
                                let mut v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                Rc::new(UH6::UH6_SetAttr(v12, name_v24, v26))
                            } else {
                                Rc::new(UH6::UH6_RemoveAttr(v12, name_v24))
                            }
                        }
                        US1::US1_ToText => {
                            Rc::new(UH6::UH6_SetText(v12, now_v17.clone()))
                        }
                        US1::US1_ToValue => {
                            Rc::new(UH6::UH6_SetValue(v12, now_v17.clone()))
                        }
                    };
                    let v34: Rc<UH5> = Rc::new(UH5::UH5_Cons(v33, v10));
                    let v35: Rc<UH7> = Rc::new(UH7::UH7_Cons(v12, v13, now_v17, v15, v11));
                    (v34, v35)
                };
                (v9, v10, v11) = (v16, s_v36, s_v37);
                continue;
            }
            UH7::UH7_Nil => {
                return (v10, v11);
            }
        }
    }
}
fn method14(mut v0: Rc<UH5>, mut s_v1: Rc<UH5>) -> Rc<UH5> {
    match Rc::unwrap_or_clone(v0) {
        UH5::UH5_Cons(v2, v3) => {
            let v2: Rc<UH6> = v2;
            let v3: Rc<UH5> = v3;
            let v4: Rc<UH5> = method14(v3, s_v1);
            Rc::new(UH5::UH5_Cons(v2, v4))
        }
        UH5::UH5_Nil => {
            s_v1
        }
    }
}
fn method15(mut v0: Rc<UH5>, mut v1: Rc<UH5>) -> Rc<UH5> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH5::UH5_Cons(v2, v3) => {
                let v2: Rc<UH6> = v2;
                let v3: Rc<UH5> = v3;
                let s_v4: Rc<UH5> = Rc::new(UH5::UH5_Cons(v2, v1));
                (v0, v1) = (v3, s_v4);
                continue;
            }
            UH5::UH5_Nil => {
                return v1;
            }
        }
    }
}
fn method16(mut v0: Rc<UH7>, mut v1: Rc<UH7>) -> Rc<UH7> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(v2, v3, v4, v5, v6) => {
                let v2: i32 = v2;
                let v3: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> Rc<str>> = v3;
                let v4: Rc<str> = v4;
                let v5: US1 = v5;
                let mut v6: Rc<UH7> = v6;
                let s_v7: Rc<UH7> = Rc::new(UH7::UH7_Cons(v2, v3, v4, v5, v1));
                (v0, v1) = (v6, s_v7);
                continue;
            }
            UH7::UH7_Nil => {
                return v1;
            }
        }
    }
}
fn method17(mut v0: Rc<UH10>, mut v1: Rc<UH10>) -> Rc<UH10> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH10::UH10_Cons(v2, v3) => {
                let v2: Rc<UH11> = v2;
                let v3: Rc<UH10> = v3;
                let s_v4: Rc<UH10> = Rc::new(UH10::UH10_Cons(v2, v1));
                (v0, v1) = (v3, s_v4);
                continue;
            }
            UH10::UH10_Nil => {
                return v1;
            }
        }
    }
}
fn method18(mut backend_v0: DomTable, mut v1: Rc<UH5>) -> () {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH5::UH5_Cons(v2, v3) => {
                let v2: Rc<UH6> = v2;
                let v3: Rc<UH5> = v3;
                match Rc::unwrap_or_clone(v2) {
                    UH6::UH6_Append(backend_v27, backend_v28) => {
                        let backend_v27: i32 = backend_v27;
                        let backend_v28: i32 = backend_v28;
                        let backend_v29: DomNode = dom_table_get(&backend_v0, backend_v27);
                        let backend_v30: DomNode = dom_table_get(&backend_v0, backend_v28);
                        dom_append(&backend_v29, &backend_v30);
                        ()
                    }
                    UH6::UH6_ClaimElement(backend_v37, backend_v38, backend_v39, _) => {
                        let backend_v37: i32 = backend_v37;
                        let backend_v38: i32 = backend_v38;
                        let backend_v39: i32 = backend_v39;
                        let backend_v41: DomNode = dom_table_get(&backend_v0, backend_v37);
                        let backend_v42: DomNode = dom_child_at(&backend_v41, backend_v38);
                        dom_table_put(&backend_v0, backend_v39, backend_v42);
                        ()
                    }
                    UH6::UH6_ClaimKeyed(backend_v49, backend_v50, backend_v51, _) => {
                        let backend_v49: i32 = backend_v49;
                        let backend_v50: Rc<str> = backend_v50;
                        let backend_v51: i32 = backend_v51;
                        let backend_v53: DomNode = dom_table_get(&backend_v0, backend_v49);
                        let backend_v54: DomNode = dom_child_keyed(&backend_v53, &*backend_v50);
                        dom_table_put(&backend_v0, backend_v51, backend_v54);
                        ()
                    }
                    UH6::UH6_ClaimText(backend_v43, backend_v44, backend_v45, _) => {
                        let backend_v43: i32 = backend_v43;
                        let backend_v44: i32 = backend_v44;
                        let backend_v45: i32 = backend_v45;
                        let backend_v47: DomNode = dom_table_get(&backend_v0, backend_v43);
                        let backend_v48: DomNode = dom_child_at(&backend_v47, backend_v44);
                        dom_table_put(&backend_v0, backend_v45, backend_v48);
                        ()
                    }
                    UH6::UH6_CloneTemplate(backend_v12, v13, backend_v14) => {
                        let backend_v12: i32 = backend_v12;
                        let mut v13: i32 = v13;
                        let backend_v14: i32 = backend_v14;
                        let v15: i32 = v13.wrapping_neg();
                        let backend_v16: i32 = v15.wrapping_sub(1i32);
                        let backend_v17: DomNode = dom_table_get(&backend_v0, backend_v16);
                        let backend_v18: DomNode = dom_clone(&backend_v17);
                        dom_table_put(&backend_v0, backend_v14, backend_v18);
                        let backend_v19: DomNode = dom_table_get(&backend_v0, backend_v12);
                        let backend_v20: DomNode = dom_table_get(&backend_v0, backend_v14);
                        dom_append(&backend_v19, &backend_v20);
                        ()
                    }
                    UH6::UH6_Create(backend_v21, backend_v22) => {
                        let backend_v21: i32 = backend_v21;
                        let backend_v22: Rc<str> = backend_v22;
                        let backend_v23: DomNode = dom_element(&*backend_v22);
                        dom_table_put(&backend_v0, backend_v21, backend_v23);
                        ()
                    }
                    UH6::UH6_CreateText(backend_v24, backend_v25) => {
                        let backend_v24: i32 = backend_v24;
                        let backend_v25: Rc<str> = backend_v25;
                        let backend_v26: DomNode = dom_text_node(&*backend_v25);
                        dom_table_put(&backend_v0, backend_v24, backend_v26);
                        ()
                    }
                    UH6::UH6_DefineTemplate(v4, v5) => {
                        let v4: i32 = v4;
                        let v5: Rc<UH5> = v5;
                        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("div"); } LIT.with(|lit| lit.clone()) };
                        let backend_v7: DomNode = dom_element(&*v6);
                        let scratch_v8: DomTable = dom_table_new(backend_v7);
                        method18(scratch_v8.clone(), v5);
                        let mut v9: i32 = v4.wrapping_neg();
                        let backend_v10: i32 = v9.wrapping_sub(1i32);
                        let backend_v11: DomNode = dom_table_get(&scratch_v8, 1i32);
                        dom_table_put(&backend_v0, backend_v10, backend_v11);
                        ()
                    }
                    UH6::UH6_InsertBefore(backend_v31, backend_v32, backend_v33) => {
                        let backend_v31: i32 = backend_v31;
                        let backend_v32: i32 = backend_v32;
                        let backend_v33: i32 = backend_v33;
                        let backend_v34: DomNode = dom_table_get(&backend_v0, backend_v31);
                        let backend_v35: DomNode = dom_table_get(&backend_v0, backend_v32);
                        let backend_v36: DomNode = dom_table_get(&backend_v0, backend_v33);
                        dom_insert_before(&backend_v34, &backend_v35, &backend_v36);
                        ()
                    }
                    UH6::UH6_Remove(i_v68) => {
                        let i_v68: i32 = i_v68;
                        let backend_v69: DomNode = dom_table_get(&backend_v0, i_v68);
                        dom_remove(&backend_v69);
                        ()
                    }
                    UH6::UH6_RemoveAttr(backend_v59, backend_v60) => {
                        let backend_v59: i32 = backend_v59;
                        let backend_v60: Rc<str> = backend_v60;
                        let backend_v61: DomNode = dom_table_get(&backend_v0, backend_v59);
                        dom_remove_attr(&backend_v61, &*backend_v60);
                        ()
                    }
                    UH6::UH6_SetAttr(backend_v55, backend_v56, backend_v57) => {
                        let backend_v55: i32 = backend_v55;
                        let backend_v56: Rc<str> = backend_v56;
                        let backend_v57: Rc<str> = backend_v57;
                        let backend_v58: DomNode = dom_table_get(&backend_v0, backend_v55);
                        dom_set_attr(&backend_v58, &*backend_v56, &*backend_v57);
                        ()
                    }
                    UH6::UH6_SetText(backend_v62, backend_v63) => {
                        let backend_v62: i32 = backend_v62;
                        let backend_v63: Rc<str> = backend_v63;
                        let backend_v64: DomNode = dom_table_get(&backend_v0, backend_v62);
                        dom_set_text(&backend_v64, &*backend_v63);
                        ()
                    }
                    UH6::UH6_SetValue(backend_v65, backend_v66) => {
                        let backend_v65: i32 = backend_v65;
                        let backend_v66: Rc<str> = backend_v66;
                        let backend_v67: DomNode = dom_table_get(&backend_v0, backend_v65);
                        dom_set_value(&backend_v67, &*backend_v66);
                        ()
                    }
                    _ => {
                        ()
                    }
                };
                v1 = v3;
                continue;
            }
            UH5::UH5_Nil => {
                return ();
            }
        }
        return ();
    }
}
fn closure6(mut v0: Rc<RefCell<Vec<(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>)>>>, mut v1: Rc<RefCell<Vec<(i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH10>, Rc<UH13>)>>>, mut v2: DomTable) -> Rc<dyn Fn(DomEvent) -> ()> {
    Rc::new(move |mut v3: DomEvent| -> () {
        let (mut v4, mut v5, mut v6, mut v7, mut v8, mut v9, mut v10, mut v11, mut v12): (i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) = v0.borrow()[0i32 as usize].clone();
        let (mut v13, mut v14, mut v15, mut v16, mut v17, mut v18, mut v19): (i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH10>, Rc<UH13>) = v1.borrow()[0i32 as usize].clone();
        let (mut v20, mut v21, mut v22, mut v23, mut v24, mut v25, mut v26, mut v27, mut v28): (i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) = method8(v16, v4, v5, v6, v7, v8, v9, v10, v11, v12);
        let (mut v29, mut v30, mut v31, mut v32, mut v33, mut v34, mut v35): (i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH10>, Rc<UH13>) = v1.borrow()[0i32 as usize].clone();
        let v36: Rc<UH10> = { thread_local!{ static CASE: Rc<UH10> = Rc::new(UH10::UH10_Nil); } CASE.with(|case| case.clone()) };
        let v37: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
        let v38: Rc<UH12> = { thread_local!{ static CASE: Rc<UH12> = Rc::new(UH12::UH12_Nil); } CASE.with(|case| case.clone()) };
        let (mut v39, mut v40, mut v41, mut v42, mut v43, mut v44, mut v45, mut v46): (Rc<UH10>, i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH13>, Rc<UH12>) = method9(v20, v21.clone(), v22.clone(), v23, v24, v25.clone(), v26.clone(), v27.clone(), v28.clone(), v34, v36, v29, v37, v31, v32, v33, v35, v38);
        let v47: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
        let v48: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
        let (mut v49, mut v50): (Rc<UH5>, Rc<UH7>) = method13(v20, v21.clone(), v22.clone(), v23, v24, v25.clone(), v26.clone(), v27.clone(), v28.clone(), v42, v47, v48);
        let v51: Rc<UH5> = method14(v49, v41);
        let v52: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
        let v53: Rc<UH5> = method15(v51, v52);
        let v54: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
        let v55: Rc<UH7> = method16(v50, v54);
        let v56: Rc<UH10> = { thread_local!{ static CASE: Rc<UH10> = Rc::new(UH10::UH10_Nil); } CASE.with(|case| case.clone()) };
        let v57: Rc<UH10> = method17(v39, v56);
        method18(v2.clone(), v53);
        v0.borrow_mut()[0i32 as usize] = (v20, v21, v22, v23, v24, v25, v26, v27, v28);
        v1.borrow_mut()[0i32 as usize] = (v40, v30, v55, v43, v44, v57, v45);
        ()
    })
}
fn spiral_main() -> i32 {
    let mut v0: DomNode = dom_body();
    let mut v1: DomTable = dom_table_new(v0);
    let v2: i32 = 0i32;
    let v3: Rc<str> = format_real_0(v2);
    let v4: i32 = 0i32;
    let v5: Rc<str> = format_real_0(v4);
    let mut v6: Rc<RefCell<Vec<(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>)>>> = Rc::new(RefCell::new(vec![<(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>)>::default(); 1i32 as usize]));
    let mut v7: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: 0i32 }));
    while method2(&v7) {
        let mut v9: i32 = v7.borrow().l0;
        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let mut v11: US0 = US0::US0_None;
        let mut v12: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> Rc<UH1>> = closure0();
        let mut v13: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)> = closure1();
        let v14: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let v15: Rc<UH0> = Rc::new(UH0::UH0_Cons(v12, v13, v14));
        let v16: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
        let v17: Rc<UH1> = Rc::new(UH1::UH1_Cons(0i32, v16));
        let v18: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32) -> (i32, Rc<str>, US0, i32, i32)> = closure2();
        let v19: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
        let v20: Rc<UH2> = Rc::new(UH2::UH2_Cons(v17, v18, v19));
        let v21: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
        let mut v22: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
        v6.borrow_mut()[v9 as usize] = (0i32, v10, v11, 0i32, 0i32, v15, v20, v21, v22);
        let v23: i32 = v9.wrapping_add(1i32);
        v7.borrow_mut().l0 = v23;
        ()
    };
    let mut v24: Rc<RefCell<Vec<(i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH10>, Rc<UH13>)>>> = Rc::new(RefCell::new(vec![<(i32, Rc<UH5>, Rc<UH7>, Rc<UH8>, Rc<UH9>, Rc<UH10>, Rc<UH13>)>::default(); 1i32 as usize]));
    let mut v25: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: 0i32 }));
    while method2(&v25) {
        let v27: i32 = v25.borrow().l0;
        let v28: Rc<UH6> = Rc::new(UH6::UH6_Listen(4i32, 0i32));
        let v29: Rc<UH6> = Rc::new(UH6::UH6_Append(4i32, 5i32));
        let v30: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("+"); } LIT.with(|lit| lit.clone()) };
        let v31: Rc<UH6> = Rc::new(UH6::UH6_CreateText(5i32, v30));
        let v32: Rc<UH6> = Rc::new(UH6::UH6_Append(2i32, 4i32));
        let v33: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("span"); } LIT.with(|lit| lit.clone()) };
        let v34: Rc<UH6> = Rc::new(UH6::UH6_Create(4i32, v33));
        let v35: Rc<UH6> = Rc::new(UH6::UH6_Append(2i32, 3i32));
        let v36: Rc<UH6> = Rc::new(UH6::UH6_CreateText(3i32, v3.clone()));
        let v37: Rc<UH6> = Rc::new(UH6::UH6_Append(1i32, 2i32));
        let v38: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("p"); } LIT.with(|lit| lit.clone()) };
        let v39: Rc<UH6> = Rc::new(UH6::UH6_Create(2i32, v38));
        let v40: Rc<UH6> = Rc::new(UH6::UH6_Append(0i32, 1i32));
        let v41: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("div"); } LIT.with(|lit| lit.clone()) };
        let v42: Rc<UH6> = Rc::new(UH6::UH6_Create(1i32, v41));
        let v43: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
        let v44: Rc<UH5> = Rc::new(UH5::UH5_Cons(v42, v43));
        let v45: Rc<UH5> = Rc::new(UH5::UH5_Cons(v40, v44));
        let v46: Rc<UH5> = Rc::new(UH5::UH5_Cons(v39, v45));
        let v47: Rc<UH5> = Rc::new(UH5::UH5_Cons(v37, v46));
        let v48: Rc<UH5> = Rc::new(UH5::UH5_Cons(v36, v47));
        let v49: Rc<UH5> = Rc::new(UH5::UH5_Cons(v35, v48));
        let v50: Rc<UH5> = Rc::new(UH5::UH5_Cons(v34, v49));
        let v51: Rc<UH5> = Rc::new(UH5::UH5_Cons(v32, v50));
        let v52: Rc<UH5> = Rc::new(UH5::UH5_Cons(v31, v51));
        let v53: Rc<UH5> = Rc::new(UH5::UH5_Cons(v29, v52));
        let v54: Rc<UH5> = Rc::new(UH5::UH5_Cons(v28, v53));
        let v55: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> Rc<str>> = closure3();
        let v56: US1 = US1::US1_ToText;
        let v57: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
        let v58: Rc<UH7> = Rc::new(UH7::UH7_Cons(3i32, v55, v5.clone(), v56, v57));
        let v59: Rc<dyn Fn(i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>) -> (i32, Rc<str>, US0, i32, i32, Rc<UH0>, Rc<UH2>, Rc<UH3>, Rc<UH4>)> = closure4();
        let v60: Rc<UH8> = { thread_local!{ static CASE: Rc<UH8> = Rc::new(UH8::UH8_Nil); } CASE.with(|case| case.clone()) };
        let v61: Rc<UH8> = Rc::new(UH8::UH8_Cons(0i32, v59, v60));
        let v62: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
        let v63: Rc<UH10> = { thread_local!{ static CASE: Rc<UH10> = Rc::new(UH10::UH10_Nil); } CASE.with(|case| case.clone()) };
        let v64: Rc<UH13> = { thread_local!{ static CASE: Rc<UH13> = Rc::new(UH13::UH13_Nil); } CASE.with(|case| case.clone()) };
        v24.borrow_mut()[v27 as usize] = (6i32, v54, v58, v61, v62, v63, v64);
        let v65: i32 = v27.wrapping_add(1i32);
        v25.borrow_mut().l0 = v65;
        ()
    };
    let v66: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("div"); } LIT.with(|lit| lit.clone()) };
    let v67: DomNode = dom_element(&*v66);
    dom_table_put(&v1, 1i32, v67);
    let v68: DomNode = dom_table_get(&v1, 0i32);
    let v69: DomNode = dom_table_get(&v1, 1i32);
    dom_append(&v68, &v69);
    let v70: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("p"); } LIT.with(|lit| lit.clone()) };
    let v71: DomNode = dom_element(&*v70);
    dom_table_put(&v1, 2i32, v71);
    let v72: DomNode = dom_table_get(&v1, 1i32);
    let v73: DomNode = dom_table_get(&v1, 2i32);
    dom_append(&v72, &v73);
    let v74: DomNode = dom_text_node(&*v3);
    dom_table_put(&v1, 3i32, v74);
    let v75: DomNode = dom_table_get(&v1, 2i32);
    let v76: DomNode = dom_table_get(&v1, 3i32);
    dom_append(&v75, &v76);
    let v77: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("span"); } LIT.with(|lit| lit.clone()) };
    let v78: DomNode = dom_element(&*v77);
    dom_table_put(&v1, 4i32, v78);
    let v79: DomNode = dom_table_get(&v1, 2i32);
    let v80: DomNode = dom_table_get(&v1, 4i32);
    dom_append(&v79, &v80);
    let v81: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("+"); } LIT.with(|lit| lit.clone()) };
    let v82: DomNode = dom_text_node(&*v81);
    dom_table_put(&v1, 5i32, v82);
    let v83: DomNode = dom_table_get(&v1, 4i32);
    let v84: DomNode = dom_table_get(&v1, 5i32);
    dom_append(&v83, &v84);
    let v85: DomNode = dom_table_get(&v1, 4i32);
    let v86: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("click"); } LIT.with(|lit| lit.clone()) };
    let v87: Rc<dyn Fn(DomEvent) -> ()> = closure6(v6, v24, v1);
    dom_listen(&v85, &*v86, v87);
    0i32
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
pub type SpiralShape_97df63ebabc3 = Mut0;
pub type SpiralShape_2617b4e49837 = Mut1;
