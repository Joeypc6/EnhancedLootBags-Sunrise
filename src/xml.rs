//! The loot-group file's XML, as JAXB reads and writes it for `LootGroups` (`LootBags.xml`): a `<LootGroups>` root, a
//! `<LootGroup>` per group with its attributes, a `<Loot>` per drop. Only that shape is read: elements, attributes,
//! comments, the XML declaration and the five entities plus numeric character references. The writer gives the file
//! JAXB's `JAXB_FORMATTED_OUTPUT` look (four-space indent, `standalone="yes"`), so a file written here loads in the
//! Java mod and the other way round.

use crate::model::{Drop, LootGroup, LootGroups};

/// One parsed element: its name, attributes in file order and children.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Element>,
}

impl Element {
    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
}

/// Parses `text` into its root element.
pub fn parse(text: &str) -> Result<Element, String> {
    let mut p = Parser { s: text.as_bytes(), i: 0 };
    p.skip_misc()?;
    let root = p.element()?;
    p.skip_misc()?;
    if p.i < p.s.len() {
        return Err(format!("content after the root element at byte {}", p.i));
    }
    Ok(root)
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn peek(&self, lit: &str) -> bool {
        self.s[self.i..].starts_with(lit.as_bytes())
    }

    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn skip_until(&mut self, end: &str) -> Result<(), String> {
        while self.i < self.s.len() {
            if self.peek(end) {
                self.i += end.len();
                return Ok(());
            }
            self.i += 1;
        }
        Err(format!("unterminated, expected {end:?}"))
    }

    /// Whitespace, comments, the declaration, processing instructions and a doctype.
    fn skip_misc(&mut self) -> Result<(), String> {
        // A UTF-8 byte order mark.
        if self.peek("\u{feff}") {
            self.i += 3;
        }
        loop {
            self.ws();
            if self.peek("<?") {
                self.skip_until("?>")?;
            } else if self.peek("<!--") {
                self.skip_until("-->")?;
            } else if self.peek("<!") {
                self.skip_until(">")?;
            } else {
                return Ok(());
            }
        }
    }

    fn name(&mut self) -> Result<String, String> {
        let start = self.i;
        while self.i < self.s.len() {
            let c = self.s[self.i];
            if c.is_ascii_whitespace() || c == b'=' || c == b'>' || c == b'/' {
                break;
            }
            self.i += 1;
        }
        if self.i == start {
            return Err(format!("a name expected at byte {start}"));
        }
        Ok(String::from_utf8_lossy(&self.s[start..self.i]).into_owned())
    }

    fn element(&mut self) -> Result<Element, String> {
        if !self.peek("<") {
            return Err(format!("'<' expected at byte {}", self.i));
        }
        self.i += 1;
        let name = self.name()?;
        let mut el = Element { name, ..Element::default() };
        loop {
            self.ws();
            if self.peek("/>") {
                self.i += 2;
                return Ok(el);
            }
            if self.peek(">") {
                self.i += 1;
                break;
            }
            let key = self.name()?;
            self.ws();
            if !self.peek("=") {
                return Err(format!("'=' expected after attribute {key}"));
            }
            self.i += 1;
            self.ws();
            let quote = *self.s.get(self.i).ok_or("attribute value expected")?;
            if quote != b'"' && quote != b'\'' {
                return Err(format!("quoted value expected for attribute {key}"));
            }
            self.i += 1;
            let start = self.i;
            while self.i < self.s.len() && self.s[self.i] != quote {
                self.i += 1;
            }
            if self.i >= self.s.len() {
                return Err(format!("unterminated value of attribute {key}"));
            }
            let raw = String::from_utf8_lossy(&self.s[start..self.i]).into_owned();
            self.i += 1;
            el.attrs.push((key, unescape(&raw)?));
        }
        // Children (text between them is ignored: the format has none).
        loop {
            while self.i < self.s.len() && self.s[self.i] != b'<' {
                self.i += 1;
            }
            if self.i >= self.s.len() {
                return Err(format!("element {} is not closed", el.name));
            }
            if self.peek("<!--") {
                self.skip_until("-->")?;
            } else if self.peek("<![CDATA[") {
                self.skip_until("]]>")?;
            } else if self.peek("</") {
                self.i += 2;
                let end = self.name()?;
                if end != el.name {
                    return Err(format!("</{end}> closes <{}>", el.name));
                }
                self.ws();
                if !self.peek(">") {
                    return Err(format!("'>' expected after </{end}"));
                }
                self.i += 1;
                return Ok(el);
            } else if self.peek("<?") {
                self.skip_until("?>")?;
            } else {
                el.children.push(self.element()?);
            }
        }
    }
}

fn unescape(raw: &str) -> Result<String, String> {
    if !raw.contains('&') {
        return Ok(raw.to_owned());
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let tail = &rest[at + 1..];
        let end = tail.find(';').ok_or_else(|| format!("unterminated entity in {raw:?}"))?;
        let ent = &tail[..end];
        match ent {
            "quot" => out.push('"'),
            "amp" => out.push('&'),
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "apos" => out.push('\''),
            _ => {
                let code = if let Some(h) = ent.strip_prefix("#x").or_else(|| ent.strip_prefix("#X")) {
                    u32::from_str_radix(h, 16).ok()
                } else if let Some(d) = ent.strip_prefix('#') {
                    d.parse().ok()
                } else {
                    None
                };
                out.push(code.and_then(char::from_u32).ok_or_else(|| format!("unknown entity &{ent};"))?);
            }
        }
        rest = &tail[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Escapes an attribute value as JAXB does (`&`, `<`, `>`, `"`).
pub fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// JAXB's `int` attribute: surrounding whitespace allowed, anything unparsable is 0 (as its lexical mapping is lenient
/// toward empty strings; a real mistake shows up in the group checks).
fn int(el: &Element, key: &str) -> i32 {
    el.attr(key).and_then(|v| v.trim().parse().ok()).unwrap_or(0)
}

/// JAXB's `boolean`: `true` or `1`.
fn boolean(el: &Element, key: &str) -> bool {
    el.attr(key).is_some_and(|v| matches!(v.trim(), "true" | "1"))
}

/// `JAXBContext.unmarshal` of `LootGroups`: the groups and their drops, unknown elements and attributes ignored.
pub fn read_groups(text: &str) -> Result<LootGroups, String> {
    let root = parse(text)?;
    if root.name != "LootGroups" {
        return Err(format!("the root element is <{}>, not <LootGroups>", root.name));
    }
    let mut groups = LootGroups::default();
    for g in root.children.iter().filter(|c| c.name == "LootGroup") {
        let mut group = LootGroup {
            id: int(g, "GroupMetaID"),
            name: g.attr("GroupName").map(str::to_owned),
            rarity: int(g, "Rarity"),
            min_items: int(g, "MinItems"),
            max_items: int(g, "MaxItems"),
            combine_with_trash: boolean(g, "CombineTrashGroup"),
            trash_group: int(g, "TrashGroup"),
            icon: g.attr("LootbagIcon").map(str::to_owned),
            drops: Vec::new(),
        };
        for d in g.children.iter().filter(|c| c.name == "Loot") {
            group.drops.push(Drop {
                identifier: d.attr("Identifier").map(str::to_owned),
                item_name: d.attr("ItemName").map(str::to_owned),
                amount: int(d, "Amount"),
                nbt: d.attr("NBTTag").map(str::to_owned),
                chance: int(d, "Chance"),
                item_group: d.attr("ItemGroup").map(str::to_owned),
                limited_drop_count: int(d, "LimitedDropCount"),
                random_amount: boolean(d, "RandomAmount"),
            });
        }
        groups.groups.push(group);
    }
    Ok(groups)
}

/// `Marshaller.marshal` with `JAXB_FORMATTED_OUTPUT`: attributes in field order, absent (null) ones left out.
pub fn write_groups(groups: &LootGroups) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<LootGroups>\n");
    for g in &groups.groups {
        out.push_str("    <LootGroup");
        push_attr(&mut out, "GroupMetaID", Some(&g.id.to_string()));
        push_attr(&mut out, "GroupName", g.name.as_deref());
        push_attr(&mut out, "Rarity", Some(&g.rarity.to_string()));
        push_attr(&mut out, "MinItems", Some(&g.min_items.to_string()));
        push_attr(&mut out, "MaxItems", Some(&g.max_items.to_string()));
        push_attr(&mut out, "CombineTrashGroup", Some(if g.combine_with_trash { "true" } else { "false" }));
        push_attr(&mut out, "TrashGroup", Some(&g.trash_group.to_string()));
        push_attr(&mut out, "LootbagIcon", g.icon.as_deref());
        if g.drops.is_empty() {
            out.push_str("/>\n");
            continue;
        }
        out.push_str(">\n");
        for d in &g.drops {
            out.push_str("        <Loot");
            push_attr(&mut out, "Identifier", d.identifier.as_deref());
            push_attr(&mut out, "ItemName", d.item_name.as_deref());
            push_attr(&mut out, "Amount", Some(&d.amount.to_string()));
            push_attr(&mut out, "NBTTag", d.nbt.as_deref());
            push_attr(&mut out, "Chance", Some(&d.chance.to_string()));
            push_attr(&mut out, "ItemGroup", d.item_group.as_deref());
            push_attr(&mut out, "LimitedDropCount", Some(&d.limited_drop_count.to_string()));
            push_attr(&mut out, "RandomAmount", Some(if d.random_amount { "true" } else { "false" }));
            out.push_str("/>\n");
        }
        out.push_str("    </LootGroup>\n");
    }
    out.push_str("</LootGroups>\n");
    out
}

fn push_attr(out: &mut String, key: &str, value: Option<&str>) {
    if let Some(v) = value {
        out.push(' ');
        out.push_str(key);
        out.push_str("=\"");
        out.push_str(&escape(v));
        out.push('"');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GTNH_SNIPPET: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<LootGroups>
    <LootGroup GroupMetaID="0" GroupName="dreamcraft.lootbag.group.trash" Rarity="0" MinItems="1" MaxItems="1" CombineTrashGroup="false" TrashGroup="0">
        <Loot Identifier="52d1" ItemName="minecraft:experience_bottle" Amount="16" NBTTag="" Chance="20" ItemGroup="" LimitedDropCount="0" RandomAmount="true"/>
        <Loot Identifier="1435" ItemName="minecraft:fish:2" Amount="1" NBTTag="{display:{Name:&quot;Nemo&quot;,Lore:[0:&quot;Looks like you found him&quot;]}}" Chance="10" ItemGroup="" LimitedDropCount="0" RandomAmount="false"/>
    </LootGroup>
    <!-- a comment -->
    <LootGroup GroupMetaID="1" GroupName="dreamcraft.lootbag.group.basic_stone_age" Rarity="0" MinItems="1" MaxItems="2" CombineTrashGroup="true" TrashGroup="0" LootbagIcon="enhancedlootbags:stone_age"/>
</LootGroups>
"#;

    #[test]
    fn reads_gtnh_format() {
        let g = read_groups(GTNH_SNIPPET).unwrap();
        assert_eq!(g.groups.len(), 2);
        assert_eq!(g.groups[0].drops.len(), 2);
        assert_eq!(g.groups[0].drops[1].nbt.as_deref(), Some("{display:{Name:\"Nemo\",Lore:[0:\"Looks like you found him\"]}}"));
        assert!(g.groups[0].drops[0].random_amount);
        assert_eq!(g.groups[1].icon.as_deref(), Some("enhancedlootbags:stone_age"));
        assert!(g.groups[1].combine_with_trash);
        assert_eq!(g.groups[1].max_items, 2);
    }

    #[test]
    fn round_trips() {
        let g = read_groups(GTNH_SNIPPET).unwrap();
        let text = write_groups(&g);
        assert_eq!(read_groups(&text).unwrap(), g);
        assert!(text.contains("NBTTag=\"{display:{Name:&quot;Nemo&quot;"));
    }

    #[test]
    fn refuses_broken_files() {
        assert!(read_groups("<LootGroups><LootGroup>").is_err());
        assert!(read_groups("<Other/>").is_err());
        assert!(read_groups("<LootGroups a=b/>").is_err());
    }

    #[test]
    fn entities() {
        assert_eq!(unescape("a&amp;b&#65;&#x42;").unwrap(), "a&bAB");
        assert!(unescape("&nope;").is_err());
    }
}
