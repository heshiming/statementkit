//! Incremental XML reader for statement exports: byte chunks in,
//! element events out.
//!
//! Resumable byte FSM mirroring `csv.rs`: peak buffer is the largest
//! single start tag, `bad` counts dropped content, nothing is passed on
//! half-parsed. The supported subset is what statement exports use:
//! elements with quoted attributes, self-closing tags; `<?…?>` and
//! `<!…>` (declaration, comment, DOCTYPE, CDATA) are skipped, and text
//! content is discarded — values live in attributes. Entities resolve
//! only the five named references (`amp lt gt quot apos`) and numeric
//! references (`&#..;`, `&#x..;`); any other `&…;` passes through
//! verbatim. Malformed UTF-8, broken quoting/tagging or a mis-nested
//! close poisons the affected element and increments `bad`. Elements
//! left open at end of stream are dropped without a count.
//!
//! [`Xml`] layers a statement-export projection on the raw parser:
//! each element becomes a `[title, RowType, cells…]` row-protocol
//! record (synthesized `Header`, additive `Fields` growth, `Data`
//! rows) and each `FlexStatement` block closes a file unit.

use crate::flexmap;
use crate::targets::metrics::bare_id;

/// One start tag: element name plus attributes in document order.
/// A self-closed element never opened a scope, so no `Close` follows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub self_closed: bool,
}

/// Materializer output: a row-protocol record, or a file-unit commit
/// carrying the malformed-element count accumulated in that unit.
#[derive(Debug, PartialEq, Eq)]
pub enum Out {
    Row(Vec<String>),
    Commit(usize),
}

/// Parser event. A self-closing tag emits only `Open` with
/// `self_closed = true`; every `Close` pairs with one `Open` that
/// opened a scope, so Open/Close always nest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Open(Element),
    Close(String),
    /// Emitted once per element dropped as malformed, alongside the
    /// `bad` count, so a consumer can attribute drops per unit.
    Bad,
}

#[derive(Default, Clone, Copy, PartialEq)]
enum State {
    #[default]
    Text,
    /// inside `<?…?>` or a non-comment, non-CDATA `<!…>`
    SkipDecl,
    /// after `<!`: deciding comment / CDATA / other
    Bang,
    /// inside `<!-- … -->`
    SkipComment,
    /// inside `<![CDATA[ … ]]>`
    SkipCdata,
    /// after `<`, before the name
    TagOpen,
    /// after `</`, reading the close name
    CloseName,
    /// reading an element name
    Name,
    /// between attributes
    Attrs,
    /// reading an attribute name
    AttrName,
    /// after an attribute name, expecting `=`
    AttrEq,
    /// after `=`, expecting a quote
    AttrQuote,
    /// inside a quoted attribute value
    AttrValue,
    /// after `/` inside a tag, expecting `>`
    SelfClose,
    /// malformed tag: swallowing until its `>`
    SkipTag,
}

#[derive(Default)]
pub struct Parser {
    state: State,
    name: Vec<u8>,
    attr_name: Vec<u8>,
    attr_value: Vec<u8>,
    attrs: Vec<(Vec<u8>, Vec<u8>)>,
    entity: Vec<u8>,
    quote: u8,
    in_entity: bool,
    bang: Vec<u8>,
    dash_run: usize,
    bracket_run: usize,
    in_tag: bool,
    bom_acc: Vec<u8>,
    bom_done: bool,
    /// Open elements; `None` marks one dropped as malformed so its
    /// close ends silently instead of counting a second time.
    open_stack: Vec<Option<String>>,
    /// Elements dropped for malformed UTF-8, broken quoting/tagging or
    /// a mis-nested close.
    pub bad: usize,
}

impl Parser {
    /// Feed one chunk; every completed element is handed to `sink`.
    pub fn feed(&mut self, data: &[u8], sink: &mut impl FnMut(Event)) {
        let mut data = data;
        if !self.bom_done {
            let take = (3 - self.bom_acc.len()).min(data.len());
            self.bom_acc.extend_from_slice(&data[..take]);
            data = &data[take..];
            if self.bom_acc.len() < 3 {
                return;
            }
            self.bom_done = true;
            let head = std::mem::take(&mut self.bom_acc);
            let replay: &[u8] = if head == b"\xEF\xBB\xBF" { &[] } else { &head };
            for &b in replay.iter().chain(data) {
                self.byte(b, sink);
            }
            return;
        }
        for &b in data {
            self.byte(b, sink);
        }
    }

    /// End of stream: a tag or skip left open is dropped as `bad`.
    pub fn finish(&mut self, sink: &mut impl FnMut(Event)) {
        if !self.bom_done {
            self.bom_done = true;
            let head = std::mem::take(&mut self.bom_acc);
            let replay: &[u8] = if head == b"\xEF\xBB\xBF" { &[] } else { &head };
            for &b in replay {
                self.byte(b, sink);
            }
        }
        if self.in_tag {
            self.bad += 1;
            sink(Event::Bad);
        }
        self.reset_tag();
        self.state = State::Text;
        self.open_stack.clear();
    }

    fn byte(&mut self, b: u8, sink: &mut impl FnMut(Event)) {
        match self.state {
            State::Text => {
                if b == b'<' {
                    self.in_tag = true;
                    self.state = State::TagOpen;
                }
            }
            State::SkipDecl => {
                if b == b'>' {
                    self.in_tag = false;
                    self.state = State::Text;
                }
            }
            State::Bang => self.bang_byte(b),
            State::SkipComment => {
                // ends on `-->`: a run of two or more dashes then `>`
                if b == b'-' {
                    self.dash_run += 1;
                } else {
                    if b == b'>' && self.dash_run >= 2 {
                        self.in_tag = false;
                        self.state = State::Text;
                    }
                    self.dash_run = 0;
                }
            }
            State::SkipCdata => {
                // ends on `]]>`
                if b == b']' {
                    self.bracket_run += 1;
                } else {
                    if b == b'>' && self.bracket_run >= 2 {
                        self.in_tag = false;
                        self.state = State::Text;
                    }
                    self.bracket_run = 0;
                }
            }
            State::TagOpen => match b {
                b'?' => self.state = State::SkipDecl,
                b'!' => {
                    self.bang.clear();
                    self.state = State::Bang;
                }
                b'/' => {
                    self.name.clear();
                    self.state = State::CloseName;
                }
                b'>' => self.drop_tag(sink),
                b'<' => {
                    self.bad += 1;
                    sink(Event::Bad);
                    self.begin_tag();
                }
                _ if b.is_ascii_whitespace() => self.drop_tag(sink),
                _ => {
                    self.name.clear();
                    self.name.push(b);
                    self.state = State::Name;
                }
            },
            State::CloseName => {
                if b == b'>' {
                    self.end_close(sink);
                } else if b == b'<' {
                    self.resync(sink);
                } else {
                    self.name.push(b);
                }
            }
            State::Name => {
                if b.is_ascii_whitespace() {
                    self.state = State::Attrs;
                } else if b == b'>' {
                    self.end_open(false, sink);
                } else if b == b'/' {
                    self.state = State::SelfClose;
                } else if b == b'<' {
                    self.resync(sink);
                } else if b == b'=' {
                    self.poison();
                } else {
                    self.name.push(b);
                }
            }
            State::Attrs => {
                if b == b'>' {
                    self.end_open(false, sink);
                } else if b == b'/' {
                    self.state = State::SelfClose;
                } else if b.is_ascii_whitespace() {
                    // attribute separator
                } else if b == b'<' {
                    self.resync(sink);
                } else if b == b'=' || b == b'"' || b == b'\'' {
                    self.poison();
                } else {
                    self.attr_name.clear();
                    self.attr_name.push(b);
                    self.state = State::AttrName;
                }
            }
            State::AttrName => {
                if b == b'=' && !self.attr_name.is_empty() {
                    self.state = State::AttrQuote;
                } else if b.is_ascii_whitespace() {
                    self.state = State::AttrEq;
                } else if b == b'<' {
                    self.resync(sink);
                } else if b == b'>' || b == b'/' || b == b'=' || b == b'"' {
                    // attribute without a value, or a stray quote
                    self.poison();
                } else {
                    self.attr_name.push(b);
                }
            }
            State::AttrEq => {
                if b == b'=' {
                    self.state = State::AttrQuote;
                } else if b == b'<' {
                    self.resync(sink);
                } else if !b.is_ascii_whitespace() {
                    self.poison();
                }
            }
            State::AttrQuote => {
                if b == b'"' || b == b'\'' {
                    self.quote = b;
                    self.attr_value.clear();
                    self.in_entity = false;
                    self.state = State::AttrValue;
                } else if !b.is_ascii_whitespace() {
                    // unquoted attribute value is outside the subset
                    self.poison();
                }
            }
            State::AttrValue => self.value_byte(b),
            State::SelfClose => {
                if b == b'>' {
                    self.end_open(true, sink);
                } else {
                    self.poison();
                }
            }
            State::SkipTag => {
                if b == b'>' {
                    self.bad += 1;
                    sink(Event::Bad);
                    self.in_tag = false;
                    self.state = State::Text;
                }
            }
        }
    }

    /// `<!` body: decide comment / CDATA / other, then skip it.
    fn bang_byte(&mut self, b: u8) {
        if self.bang.len() < 8 {
            self.bang.push(b);
        }
        if b == b'>' && !(prefix(b"--", &self.bang) || prefix(b"[CDATA[", &self.bang)) {
            self.in_tag = false;
            self.state = State::Text;
            return;
        }
        if prefix(b"--", &self.bang) {
            if self.bang.len() == 2 {
                self.dash_run = 0;
                self.state = State::SkipComment;
            }
            return;
        }
        if prefix(b"[CDATA[", &self.bang) {
            if self.bang.len() == 7 {
                self.bracket_run = 0;
                self.state = State::SkipCdata;
            }
            return;
        }
        self.state = State::SkipDecl;
    }

    fn value_byte(&mut self, b: u8) {
        if self.in_entity {
            match b {
                b';' => {
                    let raw = std::mem::take(&mut self.entity);
                    self.attr_value
                        .extend_from_slice(resolve_entity(&raw).as_bytes());
                    self.in_entity = false;
                }
                // entity bodies never contain these: the `&` was literal
                b'"' | b'\'' | b'<' | b'>' | b' ' | b'\t' | b'\n' | b'\r' | b'&' => {
                    self.attr_value.push(b'&');
                    let junk = std::mem::take(&mut self.entity);
                    self.attr_value.extend_from_slice(&junk);
                    self.in_entity = false;
                    self.value_byte(b);
                }
                _ => self.entity.push(b),
            }
            return;
        }
        if b == self.quote {
            let name = std::mem::take(&mut self.attr_name);
            let value = std::mem::take(&mut self.attr_value);
            self.attrs.push((name, value));
            self.state = State::Attrs;
        } else if b == b'&' {
            self.entity.clear();
            self.in_entity = true;
        } else if b == b'<' {
            self.poison();
        } else {
            self.attr_value.push(b);
        }
    }

    /// Malformed content: drop this tag whole, resume after its `>`.
    /// A known element name goes on the stack as a poison marker so
    /// the matching close is dropped with it, counted once.
    /// Stray `<` inside a tag: the tag is malformed and has no close
    /// of its own; the next `<` starts a fresh tag.
    fn resync(&mut self, sink: &mut impl FnMut(Event)) {
        self.bad += 1;
        sink(Event::Bad);
        self.reset_tag();
        self.begin_tag();
    }

    fn poison(&mut self) {
        let name = decode(std::mem::take(&mut self.name));
        if let Some(n) = name.filter(|n| !n.trim().is_empty()) {
            self.open_stack.push(None);
            self.name = n.into_bytes();
        }
        self.state = State::SkipTag;
    }

    /// `<` with nothing valid after it.
    fn drop_tag(&mut self, sink: &mut impl FnMut(Event)) {
        self.bad += 1;
        sink(Event::Bad);
        self.in_tag = false;
        self.state = State::Text;
    }

    fn begin_tag(&mut self) {
        self.in_tag = true;
        self.state = State::TagOpen;
    }

    fn reset_tag(&mut self) {
        self.name.clear();
        self.attr_name.clear();
        self.attr_value.clear();
        self.attrs.clear();
        self.entity.clear();
        self.bang.clear();
        self.in_entity = false;
        self.in_tag = false;
    }

    fn end_open(&mut self, self_closed: bool, sink: &mut impl FnMut(Event)) {
        self.in_tag = false;
        self.state = State::Text;
        let name = decode(std::mem::take(&mut self.name));
        let attrs: Option<Vec<(String, String)>> = std::mem::take(&mut self.attrs)
            .into_iter()
            .map(|(k, v)| Some((decode(k)?, decode(v)?)))
            .collect();
        let (name, attrs) = match (name, attrs) {
            (Some(n), Some(a)) if !n.trim().is_empty() => (n.trim().to_string(), a),
            _ => {
                self.bad += 1;
                sink(Event::Bad);
                if !self_closed {
                    self.open_stack.push(None);
                }
                return;
            }
        };
        sink(Event::Open(Element {
            name: name.clone(),
            attrs,
            self_closed,
        }));
        if !self_closed {
            self.open_stack.push(Some(name));
        }
    }

    fn end_close(&mut self, sink: &mut impl FnMut(Event)) {
        self.in_tag = false;
        self.state = State::Text;
        let name = decode(std::mem::take(&mut self.name));
        let name = match name {
            Some(n) if !n.trim().is_empty() => n.trim().to_string(),
            _ => {
                self.bad += 1;
                sink(Event::Bad);
                return;
            }
        };
        match self.open_stack.last() {
            Some(Some(top)) if *top == name => {
                self.open_stack.pop();
                sink(Event::Close(name));
            }
            // the element was already dropped as malformed: its close
            // ends with it, no second count
            Some(None) => {
                self.open_stack.pop();
            }
            _ => {
                self.bad += 1;
                sink(Event::Bad);
            }
        }
    }
}

fn decode(bytes: Vec<u8>) -> Option<String> {
    String::from_utf8(bytes).ok()
}

/// True when either side is a prefix of the other: `needle` matched so
/// far, or still possible.
fn prefix(needle: &[u8], hay: &[u8]) -> bool {
    hay.starts_with(needle) || needle.starts_with(hay)
}

/// The five named references plus numeric forms (`raw` is the bytes
/// after `&`, before `;`); anything else stays literal (`&nbsp;` and
/// stray `&…` pass through unchanged).
fn resolve_entity(raw: &[u8]) -> String {
    match raw {
        b"amp" => return "&".to_string(),
        b"lt" => return "<".to_string(),
        b"gt" => return ">".to_string(),
        b"quot" => return "\"".to_string(),
        b"apos" => return "'".to_string(),
        _ => {}
    }
    let code = match raw.strip_prefix(b"#x").or(raw.strip_prefix(b"#X")) {
        Some(h) if !h.is_empty() && h.iter().all(|c| c.is_ascii_hexdigit()) => {
            u32::from_str_radix(&String::from_utf8_lossy(h), 16).ok()
        }
        _ => match raw.strip_prefix(b"#") {
            Some(d) if !d.is_empty() && d.iter().all(|c| c.is_ascii_digit()) => {
                d.iter().try_fold(0u32, |acc, c| {
                    acc.checked_mul(10)?.checked_add((c - b'0') as u32)
                })
            }
            _ => None,
        },
    };
    match code.and_then(char::from_u32) {
        Some(c) => c.to_string(),
        None => format!("&{};", String::from_utf8_lossy(raw)),
    }
}

/// One statement block's `FlexStatement` attributes mapped to the
/// `Statement` meta protocol (plan D3). `period` is a period-kind word,
/// kept out of date parsing by name.
const META: [(&str, &str); 5] = [
    ("accountId", "Account"),
    ("fromDate", "Period From"),
    ("toDate", "Period To"),
    ("period", "Period Kind"),
    ("whenGenerated", "When Generated"),
];

/// One open element's projection state. `fields`/`header` hold the
/// section sink when this element is an attribute-less container;
/// `imp` holds the single implicit child section (rows with no
/// container, or sub-rows under a row).
struct Node {
    title: String,
    is_row: bool,
    inside: bool,
    fields: Vec<String>,
    header: bool,
    imp: Option<Box<Imp>>,
}

struct Imp {
    title: String,
    fields: Vec<String>,
    header: bool,
}

impl Node {
    fn new(title: &str, is_row: bool, inside: bool) -> Node {
        Node {
            title: title.to_string(),
            is_row,
            inside,
            fields: flexmap::prefix(title)
                .iter()
                .map(|s| s.to_string())
                .collect(),
            header: false,
            imp: None,
        }
    }

    fn imp_for(&mut self, title: &str) -> &mut Imp {
        let same = self.imp.as_ref().is_some_and(|i| i.title == title);
        let fresh = || {
            Box::new(Imp {
                title: title.to_string(),
                fields: Vec::new(),
                header: false,
            })
        };
        let slot = self.imp.get_or_insert_with(fresh);
        if !same {
            *slot = fresh();
        }
        slot
    }
}

/// One context per opened element, popped by its close, so the
/// materializer stack always matches the parser's open stack.
enum Ctx {
    Unit(Node),
    Node(Node),
}

/// Statement-export feeder: element events in, `[title, RowType,
/// cells…]` row-protocol records out. Each attribute-carrying element
/// is a row: it projects into its container's section, or into a
/// reusable implicit section keyed by element name when it sits
/// directly under the block or under another row. The first row of a
/// section synthesizes its `Header`; later rows that carry a new
/// attribute emit a `Fields` growth record before their `Data` row
/// (fields grow additively, plan D8). `FlexStatement` open emits
/// `Statement` meta records; its close commits the file unit when the
/// unit saw meta or rows, so one XML file commits one summary per
/// statement block (plan D7).
#[derive(Default)]
pub struct Xml {
    parser: Parser,
    stack: Vec<Ctx>,
    unit_content: bool,
    bad: usize,
    bad_base: usize,
    /// Non-empty statement blocks closed so far.
    pub committed: usize,
}

impl Xml {
    pub fn feed(&mut self, data: &[u8], out: &mut impl FnMut(Out)) {
        let Xml {
            parser,
            stack,
            unit_content,
            bad,
            bad_base,
            committed,
        } = self;
        parser.feed(data, &mut |ev| match ev {
            Event::Open(el) => open_el(stack, unit_content, el, out),
            Event::Close(name) => {
                close_el(stack, unit_content, committed, bad, bad_base, &name, out)
            }
            Event::Bad => *bad += 1,
        });
    }

    pub fn finish(&mut self, out: &mut impl FnMut(Out)) {
        let Xml {
            parser,
            stack,
            unit_content,
            bad,
            bad_base,
            committed,
        } = self;
        parser.finish(&mut |ev| match ev {
            Event::Open(el) => open_el(stack, unit_content, el, out),
            Event::Close(name) => {
                close_el(stack, unit_content, committed, bad, bad_base, &name, out)
            }
            Event::Bad => *bad += 1,
        });
    }

    /// True when the current statement block has produced meta or rows.
    pub fn has_unit_content(&self) -> bool {
        self.unit_content
    }

    /// Malformed elements since the last take.
    pub fn take_bad(&mut self) -> usize {
        let d = self.bad - self.bad_base;
        self.bad_base = self.bad;
        d
    }
}

fn open_el(stack: &mut Vec<Ctx>, unit_content: &mut bool, el: Element, out: &mut impl FnMut(Out)) {
    let block_open = matches!(stack.last(), Some(Ctx::Unit(_)));
    if el.name == "FlexStatement" && !block_open {
        emit_meta(&el, out, unit_content);
        if !el.self_closed {
            stack.push(Ctx::Unit(Node::new("Statement", false, true)));
        }
        return;
    }
    let inside = match stack.last() {
        Some(Ctx::Unit(_)) => true,
        Some(Ctx::Node(n)) => n.inside,
        None => false,
    };
    // The unit's base currency arrives on its AccountInformation
    // element; fire it as statement meta before any section rows so
    // row-time consumers (base-ccy filters, ccy fallbacks) see it.
    if el.name == "AccountInformation" {
        if let Some(ccy) = el
            .attrs
            .iter()
            .find(|(a, _)| a == "currency")
            .map(|(_, v)| v.trim())
        {
            if !ccy.is_empty() {
                out(Out::Row(vec![
                    "Statement".to_string(),
                    "Data".to_string(),
                    "Currency".to_string(),
                    ccy.to_string(),
                ]));
                *unit_content = true;
            }
        }
    }
    let is_row = !el.attrs.is_empty();
    if inside && is_row {
        project(stack.last_mut(), &el, out);
        *unit_content = true;
    }
    if !el.self_closed {
        stack.push(Ctx::Node(Node::new(
            &flexmap::section_title(&el.name),
            is_row,
            inside,
        )));
    }
}

/// Project one attribute-carrying element: container parents keep a
/// single section for all row children; block and row parents route
/// same-named consecutive rows through one implicit section. Wide
/// sections unfold to several rows per element (flexmap D6a).
fn project(parent: Option<&mut Ctx>, el: &Element, out: &mut impl FnMut(Out)) {
    let el_title = flexmap::section_title(&el.name);
    match parent {
        Some(Ctx::Node(p)) if !p.is_row => {
            // Rows land in the container's section, except directly
            // under the statement unit where the element names it.
            let sect = if p.title == "Statement" {
                el_title.clone()
            } else {
                p.title.clone()
            };
            if sect == "Statement of Funds" {
                match flexmap::funds_row(&el.attrs) {
                    flexmap::FundsRow::Drop => return,
                    flexmap::FundsRow::Pass => {}
                    flexmap::FundsRow::Project(title, cells) => {
                        let imp = p.imp_for(title);
                        emit_rows(title, &mut imp.fields, &mut imp.header, &[cells], out);
                        return;
                    }
                }
            }
            let rows = flexmap::reshape(&sect, &el.attrs);
            let Node {
                fields,
                header,
                title,
                ..
            } = p;
            let _ = &sect;
            emit_rows(&sect, fields, header, &rows, out);
            let _ = title;
        }
        parent => {
            let p = match parent {
                Some(Ctx::Node(p)) | Some(Ctx::Unit(p)) => p,
                None => return,
            };
            let rows = flexmap::reshape(&el_title, &el.attrs);
            let imp = p.imp_for(&el_title);
            let Imp {
                title,
                fields,
                header,
            } = imp;
            emit_rows(title, fields, header, &rows, out);
        }
    }
}

fn close_el(
    stack: &mut Vec<Ctx>,
    unit_content: &mut bool,
    committed: &mut usize,
    bad: &mut usize,
    bad_base: &mut usize,
    name: &str,
    out: &mut impl FnMut(Out),
) {
    let _ = name;
    if let Some(Ctx::Unit(_)) = stack.pop() {
        if std::mem::replace(unit_content, false) {
            *committed += 1;
            let d = *bad - *bad_base;
            *bad_base = *bad;
            out(Out::Commit(d));
        }
    }
}

fn emit_meta(el: &Element, out: &mut impl FnMut(Out), unit_content: &mut bool) {
    for (attr, key) in META {
        if let Some((_, v)) = el.attrs.iter().find(|(a, _)| a == attr) {
            let v = match attr {
                "fromDate" | "toDate" => flexmap::iso_date(v),
                "whenGenerated" => flexmap::value_form(attr, v),
                _ => v.clone(),
            };
            out(Out::Row(vec![
                "Statement".to_string(),
                "Data".to_string(),
                key.to_string(),
                v,
            ]));
            *unit_content = true;
        }
    }
    let from = el
        .attrs
        .iter()
        .find(|(a, _)| a == "fromDate")
        .map(|(_, v)| flexmap::iso_date(v));
    let to = el
        .attrs
        .iter()
        .find(|(a, _)| a == "toDate")
        .map(|(_, v)| flexmap::iso_date(v));
    if let (Some(f), Some(t)) = (from, to) {
        out(Out::Row(vec![
            "Statement".to_string(),
            "Data".to_string(),
            "Period".to_string(),
            format!("{f} - {t}"),
        ]));
    }
    // "Account ID" is the key row-account-fallback targets read; it
    // states one plain account id only. A consolidated unit names a
    // comma list or the entity name: no fire.
    if let Some((_, v)) = el.attrs.iter().find(|(a, _)| a == "accountId") {
        if plain_id(v) {
            out(Out::Row(vec![
                "Statement".to_string(),
                "Data".to_string(),
                "Account ID".to_string(),
                v.clone(),
            ]));
            *unit_content = true;
        }
    }
}

/// One account id as a plain token: letter-initial alphanumerics with
/// at least one digit.
fn plain_id(raw: &str) -> bool {
    let id = bare_id(raw);
    id.len() > 1
        && id.starts_with(|c: char| c.is_ascii_alphabetic())
        && id.bytes().all(|c| c.is_ascii_alphanumeric())
        && id.bytes().any(|c| c.is_ascii_digit())
}

fn emit_rows(
    title: &str,
    fields: &mut Vec<String>,
    header: &mut bool,
    rows: &[Vec<(String, String)>],
    out: &mut impl FnMut(Out),
) {
    for row in rows {
        let mut fresh: Vec<String> = Vec::new();
        for (name, _) in row {
            if !fields.contains(name) {
                fields.push(name.clone());
                fresh.push(name.clone());
            }
        }
        if !*header {
            let mut rec = vec![title.to_string(), "Header".to_string()];
            rec.extend(fields.iter().cloned());
            out(Out::Row(rec));
            *header = true;
        } else if !fresh.is_empty() {
            let mut rec = vec![title.to_string(), "Fields".to_string()];
            rec.extend(fresh);
            out(Out::Row(rec));
        }
        let mut rec = vec![title.to_string(), "Data".to_string()];
        for f in fields.iter() {
            let cell = row
                .iter()
                .find(|(k, _)| k == f)
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            rec.push(cell);
        }
        out(Out::Row(rec));
    }
}

#[cfg(test)]
mod tests {
    use super::{Element, Event, Parser};

    fn parse(data: &[u8], chunk: usize) -> (Vec<Event>, usize) {
        let mut xml = Parser::default();
        let mut events = Vec::new();
        {
            let mut sink = |e: Event| {
                if !matches!(e, Event::Bad) {
                    events.push(e);
                }
            };
            for part in data.chunks(chunk.max(1)) {
                xml.feed(part, &mut sink);
            }
            xml.finish(&mut sink);
        }
        (events, xml.bad)
    }

    fn all(data: &[u8]) -> (Vec<Event>, usize) {
        parse(data, usize::MAX)
    }

    fn open(name: &str, attrs: &[(&str, &str)]) -> Event {
        Event::Open(Element {
            name: name.to_string(),
            attrs: attrs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            self_closed: false,
        })
    }

    fn sopen(name: &str, attrs: &[(&str, &str)]) -> Event {
        let mut ev = open(name, attrs);
        if let Event::Open(el) = &mut ev {
            el.self_closed = true;
        }
        ev
    }

    #[test]
    fn parses_nested_and_self_closing() {
        let data = br#"<?xml version="1.0" encoding="UTF-8"?>
<FlexQueryResponse type="AF"><FlexStatements count="2">
<FlexStatement accountId="AAA0000001" fromDate="20240101">
<Trades><Tr symbol="AAA" qty="100"/><Tr/></Trades>
</FlexStatement></FlexStatements></FlexQueryResponse>"#;
        let (ev, bad) = all(data);
        assert_eq!(bad, 0);
        assert_eq!(
            ev,
            vec![
                open("FlexQueryResponse", &[("type", "AF")]),
                open("FlexStatements", &[("count", "2")]),
                open(
                    "FlexStatement",
                    &[("accountId", "AAA0000001"), ("fromDate", "20240101")]
                ),
                open("Trades", &[]),
                sopen("Tr", &[("symbol", "AAA"), ("qty", "100")]),
                sopen("Tr", &[]),
                Event::Close("Trades".into()),
                Event::Close("FlexStatement".into()),
                Event::Close("FlexStatements".into()),
                Event::Close("FlexQueryResponse".into()),
            ]
        );
    }

    #[test]
    fn decodes_entities() {
        let data =
            br#"<E a="x &amp; y &lt; z &quot;q&quot; &apos;w&apos; &#65;&#x42;&nbsp; &weird;"/>"#;
        let (ev, bad) = all(data);
        assert_eq!(bad, 0);
        let Event::Open(e) = &ev[0] else {
            panic!("open expected")
        };
        assert_eq!(
            e.attrs[0],
            (
                "a".to_string(),
                "x & y < z \"q\" 'w' AB&nbsp; &weird;".to_string()
            )
        );
    }

    #[test]
    fn skips_comment_cdata_and_text() {
        let data = br#"<A><!-- c --> <B x="1"><!-- d -->inner</B>text<![CDATA[ <C/> ]]>&amp;</A>"#;
        let (ev, bad) = all(data);
        assert_eq!(bad, 0);
        assert_eq!(
            ev,
            vec![
                open("A", &[]),
                open("B", &[("x", "1")]),
                Event::Close("B".into()),
                Event::Close("A".into()),
            ]
        );
    }

    #[test]
    fn skips_declaration_and_doctype() {
        let data = br#"<?xml version="1.0"?><!DOCTYPE FlexQueryResponse SYSTEM "x.dtd">
<?style data?><A/>"#;
        let (ev, bad) = all(data);
        assert_eq!(bad, 0);
        assert_eq!(ev, vec![sopen("A", &[])]);
    }

    #[test]
    fn strips_bom() {
        let mut data = vec![0xEF, 0xBB, 0xBF];
        data.extend_from_slice(br#"<A x="1"/>"#);
        let (ev, bad) = all(&data);
        assert_eq!(bad, 0);
        assert_eq!(ev, vec![sopen("A", &[("x", "1")])]);
    }

    #[test]
    fn tolerates_crlf_and_odd_spacing_in_markup() {
        let data = b"<A\r\n  x =\r\n \"1\"  y='2'\r\n/>\r\n<A></A>\r\n";
        let (ev, bad) = all(data);
        assert_eq!(bad, 0);
        assert_eq!(
            ev,
            vec![
                sopen("A", &[("x", "1"), ("y", "2")]),
                open("A", &[]),
                Event::Close("A".into()),
            ]
        );
    }

    #[test]
    fn malformed_forms_count_bad() {
        // unterminated quote
        let (_, bad) = all(br#"<A x="1><B/></A>"#);
        assert_eq!(bad, 1);
        // unquoted attribute
        let (_, bad) = all(br#"<A x=1/><B/>"#);
        assert_eq!(bad, 1);
        // attribute without value
        let (_, bad) = all(br#"<A x/><B/>"#);
        assert_eq!(bad, 1);
        // mis-nested close: the close is dropped, the doc continues
        let (ev, bad) = all(br#"<A><B></A></B>"#);
        assert_eq!(bad, 1);
        assert_eq!(
            ev,
            vec![open("A", &[]), open("B", &[]), Event::Close("B".into())]
        );
        // close of nothing open
        let (_, bad) = all(br#"</A><B/>"#);
        assert_eq!(bad, 1);
        // invalid UTF-8 inside a value drops only that element
        let (ev, bad) = all(b"<A x=\"\xFF\xFE\"/><B/>\xA0<A/>\xE9");
        assert_eq!(bad, 1);
        assert_eq!(ev, vec![sopen("B", &[]), sopen("A", &[])]);
        // unterminated tag at end of stream
        let (_, bad) = all(br#"<A><B x="#);
        assert_eq!(bad, 1);
        // empty tag name
        let (_, bad) = all(br#"<>"#);
        assert_eq!(bad, 1);
    }

    #[test]
    fn chunk_invariance() {
        let data =
            br#"<?xml version="1.0"?><!-- c --><R><S k="&amp;&#65;" j="x"><T/><T v="1&2"/></S>
<U><![CDATA[ raw ]]></U></R>"#;
        let want = all(data);
        assert_eq!(want.1, 0);
        for size in [1usize, 7, 4096] {
            assert_eq!(parse(data, size), want, "chunk size {size}");
        }
    }
}
