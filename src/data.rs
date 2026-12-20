//! Static data, type chart, XML dex and TOML settings.
//!
//! All numbers and rules come from the decompiled original TPDP Battle Helper
//! (CN-Fixed) and its Config files; see MECHANICS.md for sources.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

// ---------------------------------------------------------------------------
// Elemental types (ElementalType.Init in the original assembly)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Element {
    Dream,
    Void,
    Fire,
    Water,
    Nature,
    Earth,
    Steel,
    Wind,
    Electric,
    Light,
    Dark,
    Nether,
    Poison,
    Fighting,
    Illusion,
    Sound,
    Warped,
}

pub const ELEMENTS: [Element; 17] = [
    Element::Dream,
    Element::Void,
    Element::Fire,
    Element::Water,
    Element::Nature,
    Element::Earth,
    Element::Steel,
    Element::Wind,
    Element::Electric,
    Element::Light,
    Element::Dark,
    Element::Nether,
    Element::Poison,
    Element::Fighting,
    Element::Illusion,
    Element::Sound,
    Element::Warped,
];

impl Element {
    pub fn all() -> &'static [Element] {
        &ELEMENTS
    }

    pub fn id(self) -> u8 {
        match self {
            Element::Dream => 0,
            Element::Void => 1,
            Element::Fire => 2,
            Element::Water => 3,
            Element::Nature => 4,
            Element::Earth => 5,
            Element::Steel => 6,
            Element::Wind => 7,
            Element::Electric => 8,
            Element::Light => 9,
            Element::Dark => 10,
            Element::Nether => 11,
            Element::Poison => 12,
            Element::Fighting => 13,
            Element::Illusion => 14,
            Element::Sound => 15,
            Element::Warped => 16,
        }
    }

    /// Name used in Config/Puppets.xml and Config/Skills.xml.
    pub fn name_en(self) -> &'static str {
        match self {
            Element::Dream => "DREAM",
            Element::Void => "VOID",
            Element::Fire => "FIRE",
            Element::Water => "WATER",
            Element::Nature => "NATURE",
            Element::Earth => "EARTH",
            Element::Steel => "STEEL",
            Element::Wind => "WIND",
            Element::Electric => "ELECTRIC",
            Element::Light => "LIGHT",
            Element::Dark => "DARK",
            Element::Nether => "NETHER",
            Element::Poison => "POISON",
            Element::Fighting => "FIGHTING",
            Element::Illusion => "ILLUSION",
            Element::Sound => "SOUND",
            Element::Warped => "WARPED",
        }
    }

    /// Chinese names matching the original CN-Fixed type icons.
    pub fn name_cn(self) -> &'static str {
        match self {
            Element::Dream => "梦",
            Element::Void => "无",
            Element::Fire => "火",
            Element::Water => "水",
            Element::Nature => "自然",
            Element::Earth => "大地",
            Element::Steel => "钢铁",
            Element::Wind => "风",
            Element::Electric => "雷",
            Element::Light => "光",
            Element::Dark => "暗",
            Element::Nether => "冥",
            Element::Poison => "毒",
            Element::Fighting => "格斗",
            Element::Illusion => "幻",
            Element::Sound => "音",
            Element::Warped => "歪",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Element::Dream => "dream",
            Element::Void => "void",
            Element::Fire => "fire",
            Element::Water => "water",
            Element::Nature => "nature",
            Element::Earth => "earth",
            Element::Steel => "steel",
            Element::Wind => "wind",
            Element::Electric => "electric",
            Element::Light => "light",
            Element::Dark => "dark",
            Element::Nether => "nether",
            Element::Poison => "poison",
            Element::Fighting => "fighting",
            Element::Illusion => "illusion",
            Element::Sound => "sound",
            Element::Warped => "warped",
        }
    }

    pub fn from_name(name: &str) -> Option<Element> {
        let n = name.trim();
        ELEMENTS
            .iter()
            .copied()
            .find(|e| e.name_en().eq_ignore_ascii_case(n))
    }

    /// Defensive weaknesses: attacking types that deal 2x. ElementalType.Init.
    pub fn weak_to(self) -> &'static [Element] {
        use Element::*;
        match self {
            Dream => &[],
            Void => &[Dark],
            Fire => &[Water, Earth],
            Water => &[Nature, Electric, Poison],
            Nature => &[Fire, Steel, Poison],
            Earth => &[Water, Nature, Fighting],
            Steel => &[Fire, Earth, Fighting, Warped],
            Wind => &[Steel, Electric, Warped],
            Electric => &[Earth],
            Light => &[Dark, Illusion],
            Dark => &[Steel, Light, Fighting],
            Nether => &[Light, Dark, Nether],
            Poison => &[Earth, Wind],
            Fighting => &[Wind, Sound],
            Illusion => &[Illusion, Sound, Warped],
            Sound => &[Wind, Electric],
            Warped => &[Poison, Fighting, Sound],
        }
    }

    /// Defensive resistances: attacking types that deal 0.5x. ElementalType.Init.
    pub fn resistant_to(self) -> &'static [Element] {
        use Element::*;
        match self {
            Dream => &[],
            Void => &[],
            Fire => &[Fire, Nature, Steel],
            Water => &[Fire, Water, Steel, Light],
            Nature => &[Water, Nature, Earth, Electric, Light],
            Earth => &[Fire, Poison],
            Steel => &[Steel, Wind, Illusion],
            Wind => &[Nature, Fighting, Sound],
            Electric => &[Wind, Electric],
            Light => &[Void, Electric, Light, Nether, Sound],
            Dark => &[Void, Dark, Warped],
            Nether => &[Poison, Illusion],
            Poison => &[Nature, Poison, Fighting, Warped],
            Fighting => &[Earth, Dark, Warped],
            Illusion => &[Light, Dark, Fighting],
            Sound => &[Water, Nether, Sound],
            Warped => &[Steel, Warped],
        }
    }

    /// Defensive immunities: attacking types that deal 0x. ElementalType.Init.
    pub fn immune_to(self) -> &'static [Element] {
        use Element::*;
        match self {
            Dream => &[],
            Void => &[Illusion],
            Fire => &[],
            Water => &[],
            Nature => &[],
            Earth => &[Electric],
            Steel => &[Poison],
            Wind => &[Earth],
            Electric => &[],
            Light => &[],
            Dark => &[],
            Nether => &[Fighting],
            Poison => &[],
            Fighting => &[],
            Illusion => &[Void],
            Sound => &[],
            Warped => &[Wind],
        }
    }

    /// ElementalType.AttackMultiplierAgainst(ElementalType type).
    pub fn attack_multiplier_against_type(self, defender: Element) -> f64 {
        if defender.weak_to().contains(&self) {
            2.0
        } else if defender.resistant_to().contains(&self) {
            0.5
        } else if defender.immune_to().contains(&self) {
            0.0
        } else {
            1.0
        }
    }

    /// ElementalType.AttackMultiplierAgainst(ElementalType? type1, ElementalType? type2).
    pub fn attack_multiplier_against(self, type1: Element, type2: Option<Element>) -> f64 {
        let mut m = 1.0;
        m *= self.attack_multiplier_against_type(type1);
        if let Some(t2) = type2 {
            m *= self.attack_multiplier_against_type(t2);
        }
        m
    }
}

// ---------------------------------------------------------------------------
// Puppet / skill data
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct StyleEntry {
    pub id: u8,
    pub name: String,
    pub type1: Element,
    pub type2: Option<Element>,
    pub ability1: String,
    pub ability2: String,
    pub hp: i32,
    pub fatk: i32,
    pub fdef: i32,
    pub satk: i32,
    pub sdef: i32,
    pub spd: i32,
}

impl StyleEntry {
    pub fn style_name_cn(&self) -> String {
        match self.name.to_ascii_uppercase().as_str() {
            "NORMAL" => "通常".to_string(),
            "DEFENSE" => "防御".to_string(),
            "POWER" => "力量".to_string(),
            "EXTRA" => "额外".to_string(),
            "SPEED" => "速度".to_string(),
            "ASSIST" => "辅助".to_string(),
            _ => self.name.clone(),
        }
    }

    /// StyleDexEntry.IsSuperWeakTo: weak to BOTH types (4x).
    pub fn super_weak_to(&self) -> Vec<Element> {
        let a = self.type1.weak_to();
        let b = self.type2.map(|t| t.weak_to()).unwrap_or(&[]);
        let mut out: Vec<Element> = a.iter().copied().filter(|e| b.contains(e)).collect();
        out.sort_by_key(|e| e.id());
        out
    }

    /// StyleDexEntry.IsWeakTo (exact original algorithm, including its
    /// interaction with immunities).
    pub fn weak_to(&self) -> Vec<Element> {
        let a = self.type1.weak_to();
        let b = self.type2.map(|t| t.weak_to()).unwrap_or(&[]);
        let ra = self.type1.resistant_to();
        let rb = self.type2.map(|t| t.resistant_to()).unwrap_or(&[]);
        let mut out: Vec<Element> = Vec::new();
        for &e in a {
            if !b.contains(&e) && !rb.contains(&e) {
                out.push(e);
            }
        }
        for &e in b {
            if !a.contains(&e) && !ra.contains(&e) && !out.contains(&e) {
                out.push(e);
            }
        }
        out.sort_by_key(|e| e.id());
        out
    }

    /// StyleDexEntry.IsResistantTo.
    pub fn resistant_to(&self) -> Vec<Element> {
        let wa = self.type1.weak_to();
        let wb = self.type2.map(|t| t.weak_to()).unwrap_or(&[]);
        let a = self.type1.resistant_to();
        let b = self.type2.map(|t| t.resistant_to()).unwrap_or(&[]);
        let mut out: Vec<Element> = Vec::new();
        for &e in a {
            if !wb.contains(&e) && !b.contains(&e) {
                out.push(e);
            }
        }
        for &e in b {
            if !wa.contains(&e) && !a.contains(&e) && !out.contains(&e) {
                out.push(e);
            }
        }
        out.sort_by_key(|e| e.id());
        out
    }

    /// StyleDexEntry.IsSuperResistantTo: resists BOTH types (0.25x).
    pub fn super_resistant_to(&self) -> Vec<Element> {
        let a = self.type1.resistant_to();
        let b = self.type2.map(|t| t.resistant_to()).unwrap_or(&[]);
        let mut out: Vec<Element> = a.iter().copied().filter(|e| b.contains(e)).collect();
        out.sort_by_key(|e| e.id());
        out
    }

    /// StyleDexEntry.IsImmuneTo: union of both types' immunities.
    pub fn immune_to(&self) -> Vec<Element> {
        let mut out: Vec<Element> = self.type1.immune_to().to_vec();
        if let Some(t2) = self.type2 {
            for &e in t2.immune_to() {
                if !out.contains(&e) {
                    out.push(e);
                }
            }
        }
        out.sort_by_key(|e| e.id());
        out
    }
}

#[derive(Clone, Debug)]
pub struct PuppetEntry {
    pub id: u16,
    pub name: String,
    pub dex_id: i16,
    pub cost: i16,
    pub styles: HashMap<u8, StyleEntry>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    Focus,
    Spread,
    Status,
}

impl Category {
    pub fn from_name(s: &str) -> Option<Category> {
        match s.trim().to_ascii_uppercase().as_str() {
            "FOCUS" => Some(Category::Focus),
            "SPREAD" => Some(Category::Spread),
            "STATUS" => Some(Category::Status),
            _ => None,
        }
    }
    pub fn name_cn(self) -> &'static str {
        match self {
            Category::Focus => "集中攻击",
            Category::Spread => "扩散攻击",
            Category::Status => "变化",
        }
    }
    pub fn damaging(self) -> bool {
        !matches!(self, Category::Status)
    }
}

#[derive(Clone, Debug)]
pub struct SkillEntry {
    pub id: u16,
    pub name: String,
    pub description: String,
    pub skill_type: Element,
    pub category: Category,
    pub sp: i32,
    pub accuracy: i32,
    pub power: i32,
    pub priority: i16,
}

// ---------------------------------------------------------------------------
// Minimal XML parser (enough for Puppets.xml / Skills.xml)
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
struct XmlNode {
    name: String,
    attrs: Vec<(String, String)>,
    children: Vec<XmlNode>,
    text: String,
}

impl XmlNode {
    fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
    fn child(&self, name: &str) -> Option<&XmlNode> {
        self.children.iter().find(|c| c.name == name)
    }
    fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a XmlNode> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }
    fn inner_trim(&self) -> &str {
        self.text.trim()
    }
}

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        rest = &rest[pos..];
        let end = rest.find(';');
        if let Some(e) = end {
            let ent = &rest[1..e];
            let decoded = match ent {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => None,
            };
            if let Some(c) = decoded {
                out.push(c);
                rest = &rest[e + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

fn parse_xml(input: &str) -> Result<XmlNode, String> {
    let mut root: Option<XmlNode> = None;
    let mut stack: Vec<XmlNode> = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0usize;
    let len = bytes.len();

    while i < len {
        if bytes[i] == b'<' {
            if input[i..].starts_with("<!--") {
                if let Some(p) = input[i + 4..].find("-->") {
                    i = i + 4 + p + 3;
                    continue;
                }
                break;
            }
            if input[i..].starts_with("<?") {
                if let Some(p) = input[i + 2..].find("?>") {
                    i = i + 2 + p + 2;
                    continue;
                }
                break;
            }
            if input[i..].starts_with("<![CDATA[") {
                if let Some(p) = input[i + 9..].find("]]>") {
                    let text = &input[i + 9..i + 9 + p];
                    if let Some(top) = stack.last_mut() {
                        top.text.push_str(text);
                    }
                    i = i + 9 + p + 3;
                    continue;
                }
                break;
            }
            if input[i..].starts_with("<!") {
                if let Some(p) = input[i + 2..].find('>') {
                    i = i + 2 + p + 1;
                    continue;
                }
                break;
            }
            // Find tag end, respecting quotes.
            let mut j = i + 1;
            let mut quote: u8 = 0;
            while j < len {
                let c = bytes[j];
                if quote != 0 {
                    if c == quote {
                        quote = 0;
                    }
                } else if c == b'"' || c == b'\'' {
                    quote = c;
                } else if c == b'>' {
                    break;
                }
                j += 1;
            }
            if j >= len {
                break;
            }
            let tag = &input[i + 1..j];
            i = j + 1;
            if let Some(rest) = tag.strip_prefix('/') {
                let name = rest.trim();
                if let Some(node) = stack.pop() {
                    if node.name == name {
                        if let Some(parent) = stack.last_mut() {
                            parent.children.push(node);
                        } else {
                            root = Some(node);
                        }
                    } else {
                        return Err(format!("XML closing tag mismatch: </{}> vs <{}>", name, node.name));
                    }
                }
                continue;
            }
            let self_closing = tag.trim_end().ends_with('/');
            let tag_body = tag.trim_end().trim_end_matches('/').trim();
            let name_end = tag_body
                .find(|c: char| c.is_whitespace())
                .unwrap_or(tag_body.len());
            let name = tag_body[..name_end].to_string();
            let mut attrs = Vec::new();
            let mut k = name_end;
            let tb = tag_body.as_bytes();
            while k < tb.len() {
                while k < tb.len() && (tb[k] as char).is_whitespace() {
                    k += 1;
                }
                if k >= tb.len() {
                    break;
                }
                let key_start = k;
                while k < tb.len() && tb[k] != b'=' && !(tb[k] as char).is_whitespace() {
                    k += 1;
                }
                let key = tag_body[key_start..k].to_string();
                while k < tb.len() && (tb[k] as char).is_whitespace() {
                    k += 1;
                }
                if k < tb.len() && tb[k] == b'=' {
                    k += 1;
                }
                while k < tb.len() && (tb[k] as char).is_whitespace() {
                    k += 1;
                }
                if k >= tb.len() {
                    break;
                }
                let q = tb[k];
                if q == b'"' || q == b'\'' {
                    k += 1;
                    let val_start = k;
                    while k < tb.len() && tb[k] != q {
                        k += 1;
                    }
                    let val = decode_entities(&tag_body[val_start..k.min(tb.len())]);
                    if k < tb.len() {
                        k += 1;
                    }
                    attrs.push((key, val));
                } else {
                    let val_start = k;
                    while k < tb.len() && !(tb[k] as char).is_whitespace() {
                        k += 1;
                    }
                    let val = decode_entities(&tag_body[val_start..k]);
                    attrs.push((key, val));
                }
            }
            let node = XmlNode {
                name,
                attrs,
                children: Vec::new(),
                text: String::new(),
            };
            if self_closing {
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else {
                    root = Some(node);
                }
            } else {
                stack.push(node);
            }
        } else {
            let next = input[i..].find('<').map(|p| i + p).unwrap_or(len);
            let text = decode_entities(&input[i..next]);
            if let Some(top) = stack.last_mut() {
                top.text.push_str(&text);
            }
            i = next;
        }
    }
    if root.is_none() {
        if let Some(node) = stack.pop() {
            root = Some(node);
        }
    }
    root.ok_or_else(|| "XML root element missing".to_string())
}

fn parse_hex_u16(s: &str) -> Result<u16, String> {
    let t = s.trim();
    let t = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")).unwrap_or(t);
    u16::from_str_radix(t, 16).map_err(|e| format!("bad hex '{}': {}", s, e))
}

fn parse_hex_u32(s: &str) -> Result<u32, String> {
    let t = s.trim();
    let t = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")).unwrap_or(t);
    u32::from_str_radix(t, 16).map_err(|e| format!("bad hex '{}': {}", s, e))
}

// ---------------------------------------------------------------------------
// Dex
// ---------------------------------------------------------------------------

pub struct Dex {
    pub puppets: HashMap<u16, PuppetEntry>,
    pub skills: HashMap<u16, SkillEntry>,
    pub demo_skills: [u16; 4],
}

impl Default for Dex {
    fn default() -> Self {
        Self {
            puppets: HashMap::new(),
            skills: HashMap::new(),
            demo_skills: [0; 4],
        }
    }
}

impl Dex {
    pub fn load(config_dir: &Path) -> Result<Dex, String> {
        let puppets_path = config_dir.join("Puppets.xml");
        let skills_path = config_dir.join("Skills.xml");

        let puppets_text = fs::read_to_string(&puppets_path)
            .map_err(|e| format!("读取 {} 失败：{}", puppets_path.display(), e))?;
        let skills_text = fs::read_to_string(&skills_path)
            .map_err(|e| format!("读取 {} 失败：{}", skills_path.display(), e))?;

        let mut dex = Dex::default();
        dex.load_puppets(&puppets_text)?;
        dex.load_skills(&skills_text)?;
        dex.pick_demo_skills();
        Ok(dex)
    }

    fn load_puppets(&mut self, text: &str) -> Result<(), String> {
        let root = parse_xml(text)?;
        for pnode in root.children_named("puppet") {
            let id_str = pnode.attr("id").ok_or("puppet missing id")?;
            let id = parse_hex_u16(id_str)?;
            let name = pnode
                .child("name")
                .map(|n| n.inner_trim().to_string())
                .unwrap_or_else(|| pnode.attr("name").unwrap_or("?").to_string());
            let dex_id = pnode
                .child("dexId")
                .and_then(|n| n.inner_trim().parse::<i16>().ok())
                .unwrap_or(0);
            let cost = pnode
                .child("cost")
                .and_then(|n| n.inner_trim().parse::<i16>().ok())
                .unwrap_or(0);
            let mut styles = HashMap::new();
            if let Some(styles_node) = pnode.child("styles") {
                for snode in styles_node.children_named("style") {
                    let sid = snode
                        .attr("id")
                        .and_then(|s| s.trim().parse::<u8>().ok())
                        .unwrap_or(0);
                    let sname = snode
                        .attr("name")
                        .unwrap_or("?")
                        .to_string();
                    let type1 = snode
                        .child("type1")
                        .and_then(|n| Element::from_name(n.inner_trim()))
                        .unwrap_or(Element::Void);
                    let type2 = snode
                        .child("type2")
                        .and_then(|n| Element::from_name(n.inner_trim()));
                    let stats = snode.child("baseStats");
                    let stat = |key: &str| -> i32 {
                        stats
                            .and_then(|st| st.child(key))
                            .and_then(|n| n.inner_trim().parse::<i32>().ok())
                            .unwrap_or(0)
                    };
                    let ability1 = snode
                        .child("ability1")
                        .map(|n| n.inner_trim().to_string())
                        .unwrap_or_default();
                    let ability2 = snode
                        .child("ability2")
                        .map(|n| n.inner_trim().to_string())
                        .unwrap_or_default();
                    styles.insert(
                        sid,
                        StyleEntry {
                            id: sid,
                            name: sname,
                            type1,
                            type2,
                            ability1,
                            ability2,
                            hp: stat("HP"),
                            fatk: stat("FAtk"),
                            fdef: stat("FDef"),
                            satk: stat("SAtk"),
                            sdef: stat("SDef"),
                            spd: stat("Spd"),
                        },
                    );
                }
            }
            self.puppets.insert(
                id,
                PuppetEntry {
                    id,
                    name,
                    dex_id,
                    cost,
                    styles,
                },
            );
        }
        if self.puppets.is_empty() {
            return Err("Puppets.xml 中没有读取到人形数据".to_string());
        }
        Ok(())
    }

    fn load_skills(&mut self, text: &str) -> Result<(), String> {
        let root = parse_xml(text)?;
        for snode in root.children_named("skill") {
            let id = parse_hex_u16(snode.attr("id").ok_or("skill missing id")?)?;
            let name = snode
                .child("name")
                .map(|n| n.inner_trim().to_string())
                .unwrap_or_else(|| snode.attr("name").unwrap_or("?").to_string());
            let description = snode
                .child("description")
                .map(|n| n.inner_trim().to_string())
                .unwrap_or_default();
            let skill_type = snode
                .child("type")
                .and_then(|n| Element::from_name(n.inner_trim()))
                .unwrap_or(Element::Void);
            let category = snode
                .child("category")
                .and_then(|n| Category::from_name(n.inner_trim()))
                .unwrap_or(Category::Status);
            let num = |key: &str| -> i32 {
                snode
                    .child(key)
                    .and_then(|n| n.inner_trim().parse::<i32>().ok())
                    .unwrap_or(0)
            };
            let priority = snode
                .child("priority")
                .and_then(|n| n.inner_trim().parse::<i16>().ok())
                .unwrap_or(0);
            self.skills.insert(
                id,
                SkillEntry {
                    id,
                    name,
                    description,
                    skill_type,
                    category,
                    sp: num("sp"),
                    accuracy: num("accuracy"),
                    power: num("power"),
                    priority,
                },
            );
        }
        if self.skills.is_empty() {
            return Err("Skills.xml 中没有读取到技能数据".to_string());
        }
        Ok(())
    }

    fn pick_demo_skills(&mut self) {
        // Pick one damaging skill of EARTH, ELECTRIC, SOUND and FIRE so the
        // demo shows x2, x0.25, x0.5 and x1 against Marisa (Light/Electric).
        let wanted = [
            Element::Earth,
            Element::Electric,
            Element::Sound,
            Element::Fire,
        ];
        let mut keys: Vec<u16> = self.skills.keys().copied().collect();
        keys.sort();
        for (i, el) in wanted.iter().enumerate() {
            let found = keys.iter().copied().find(|id| {
                self.skills
                    .get(id)
                    .map(|s| s.skill_type == *el && s.category.damaging() && s.power > 0)
                    .unwrap_or(false)
            });
            self.demo_skills[i] = found.unwrap_or(0);
        }
    }

    pub fn resolve(&self, puppet_id: u16, style_id: u8) -> Option<(&PuppetEntry, &StyleEntry)> {
        let p = self.puppets.get(&puppet_id)?;
        let s = p.styles.get(&style_id)?;
        Some((p, s))
    }

    pub fn skill(&self, id: u16) -> Option<&SkillEntry> {
        self.skills.get(&id)
    }
}

/// Original PageBattleMove.ReplaceEffectivenessImage + SetPlayerSkills logic.
/// Returns None for the "blank" icon (non-damaging skill / unknown / no enemy).
pub fn skill_multiplier(
    skill: Option<&SkillEntry>,
    enemy_style: Option<&StyleEntry>,
) -> Option<f64> {
    let s = skill?;
    let e = enemy_style?;
    if !s.category.damaging() {
        return None;
    }
    Some(s.skill_type.attack_multiplier_against(e.type1, e.type2))
}

/// Original PageBattleMove.ReplaceEffectivenessImage (RVA 0x51F8 / VA 0x4051F8)
/// checks the multiplier with exact equality against 0, 0.25, 0.5, 1, 2 and 4;
/// every other value falls through to `blank_*`. The type chart only produces
/// products of {0, 0.5, 1, 2}, so the exact match and the rounded version agree
/// on real data, but the rebuild now follows the original equality directly.
pub fn multiplier_icon_key(m: Option<f64>) -> &'static str {
    match m {
        None => "blank",
        Some(v) if v == 0.0 => "x0",
        Some(v) if v == 0.25 => "x0.25",
        Some(v) if v == 0.5 => "x0.5",
        Some(v) if v == 1.0 => "x1",
        Some(v) if v == 2.0 => "x2",
        Some(v) if v == 4.0 => "x4",
        Some(_) => "blank",
    }
}

pub fn multiplier_label(m: Option<f64>) -> String {
    match multiplier_icon_key(m) {
        "x0" => "×0 无效".to_string(),
        "x0.25" => "×0.25 强抵抗".to_string(),
        "x0.5" => "×0.5 抵抗".to_string(),
        "x1" => "×1 普通".to_string(),
        "x2" => "×2 克制".to_string(),
        "x4" => "×4 超克".to_string(),
        _ => "—".to_string(),
    }
}

/// Original PageBattleMove.Loop (RVA 0x44EC) calls SetPlayerSkills only when
/// all four skill ids are non-zero:
///   flag3 = id1 != 0 && id2 != 0 && id3 != 0 && id4 != 0
/// and an enemy puppet was found (`flag2`). Any zero id (empty slot) leaves the
/// original panel unchanged; the rebuild uses this gate to show blanks instead.
pub fn skills_all_nonzero(skills: &[u16; 4]) -> bool {
    skills.iter().all(|&id| id != 0)
}

/// Original PageBattleMove.Loop + SetPlayerSkills update rule:
///   if ((skillChanged || enemyChanged) && flag3 && flag2) SetPlayerSkills(...)
/// where flag3 = all four skill ids non-zero and flag2 = enemy puppet resolved.
/// The four computed multipliers replace the displayed icons only when this
/// gate opens; while it is closed the original WPF controls keep their last
/// image (the rebuild caches the last returned array for the same behaviour).
pub fn skill_multipliers_if_valid(
    skills: &[u16; 4],
    enemy_style: Option<&StyleEntry>,
    dex: &Dex,
) -> Option<[Option<f64>; 4]> {
    if !skills_all_nonzero(skills) {
        return None;
    }
    let enemy = enemy_style?;
    Some(std::array::from_fn(|i| {
        skill_multiplier(dex.skill(skills[i]), Some(enemy))
    }))
}

/// Original PageBattleMain stat normalisers (SetPlayerBaseStats RVA 0x322C,
/// SetEnemyBaseStats RVA 0x397C / VA 0x40397C).
pub const STAT_DENOM_HP: f64 = 250.0;
pub const STAT_DENOM_FATK: f64 = 165.0;
pub const STAT_DENOM_FDEF: f64 = 205.0;
pub const STAT_DENOM_SATK: f64 = 165.0;
pub const STAT_DENOM_SDEF: f64 = 205.0;
pub const STAT_DENOM_SPD: f64 = 205.0;

/// n = value / denominator, exactly as the original computes it (no clamp):
///   baseHP = BaseStats.HP / 250.0; baseFAtk = BaseStats.FAtk / 165.0; ...
/// Real Puppets.xml styles have HP 255, FDef 255 and SDef 255, so n can be
/// slightly greater than 1 and the original bar width / colour use that value.
pub fn stat_normalised(value: i32, denom: f64) -> f64 {
    if denom == 0.0 {
        return 0.0;
    }
    value as f64 / denom
}

/// C# unchecked `(byte)(double)` conversion as executed by .NET on x64:
/// truncate toward zero to int32, then keep the low 8 bits. Verified with a
/// .NET run: (byte)(255.0 * (1.0 - 255.0/250.0)) = 251,
/// (byte)(255.0 * 255.0/250.0) = 4, (byte)(64.0 * 255.0/205.0) = 79.
pub fn csharp_unchecked_byte(v: f64) -> u8 {
    (v as i32) as u8
}

/// Original stat bar colour:
///   R = (byte)(255 * (1 - n)), G = (byte)(255 * n), B = (byte)(64 * n)
pub fn stat_bar_rgb(n: f64) -> (u8, u8, u8) {
    (
        csharp_unchecked_byte(255.0 * (1.0 - n)),
        csharp_unchecked_byte(255.0 * n),
        csharp_unchecked_byte(64.0 * n),
    )
}

/// Original PageOverworld.SetMinimapImage (RVA 0x56E8 / VA 0x4056E8):
/// prepend '0' while the decimal id has fewer than 3 digits.
pub fn map_id_text(map_id: u16) -> String {
    format!("{:03}", map_id)
}

/// Original MainWindow.Reposition (RVA 0x25F0) and Page*.Loop throttle:
///   (double)(1000 / App.*_REFRESH_RATE)
/// Both operands are integral in the original IL (long division), so 30 Hz
/// becomes a 33 ms interval, not 33.333... ms.
pub fn refresh_interval_secs(rate_hz: i64) -> f64 {
    let rate = rate_hz.max(1);
    (1000 / rate) as f64 / 1000.0
}

// ---------------------------------------------------------------------------
// Settings (Config/AppSettings.toml)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Settings {
    pub game_titles: Vec<String>,
    pub aspect_ratio: f64,
    pub titlebar_height: i64,
    pub window_width_offset: i64,
    pub reposition_refresh_rate: i64,
    pub content_refresh_rate: i64,
    pub addr_battle_flag: u32,
    pub addr_battle_context_menu: u32,
    pub addr_map_id: u32,
    pub addr_player_puppet: u32,
    pub addr_enemy_puppet: u32,
    pub addr_player_skills: u32,
    pub loaded_from: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            game_titles: vec![
                "TPDP Shard of Dreams".to_string(),
                "TPDP v1.".to_string(),
                "幻想人形演舞 -梦之碎片-".to_string(),
            ],
            aspect_ratio: 16.0 / 9.0,
            titlebar_height: 40,
            window_width_offset: 16,
            reposition_refresh_rate: 30,
            content_refresh_rate: 30,
            // Default values from the original GameHook field initialisers.
            addr_battle_flag: 0x93C0DF,
            addr_battle_context_menu: 0x93C164,
            addr_map_id: 0x9969BC,
            addr_player_puppet: 0xC59FDB,
            addr_enemy_puppet: 0xC5A510,
            addr_player_skills: 0xC59FED,
            loaded_from: "(defaults)".to_string(),
        }
    }
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_str: Option<char> = None;
    let bytes = line.as_bytes();
    let mut cut = line.len();
    for (i, &b) in bytes.iter().enumerate() {
        let c = b as char;
        if let Some(q) = in_str {
            if c == q {
                in_str = None;
            }
        } else if c == '"' || c == '\'' {
            in_str = Some(c);
        } else if c == '#' {
            cut = i;
            break;
        }
    }
    &line[..cut]
}

fn unquote(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2
        && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')))
    {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

fn parse_int_value(s: &str) -> Option<i64> {
    let t = unquote(s);
    let t = t.trim().replace('_', "");
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        i64::from_str_radix(hex, 16).ok()
    } else if let Some(hex) = t.strip_prefix("0b").or_else(|| t.strip_prefix("0B")) {
        i64::from_str_radix(hex, 2).ok()
    } else if let Some(oct) = t.strip_prefix("0o").or_else(|| t.strip_prefix("0O")) {
        i64::from_str_radix(oct, 8).ok()
    } else {
        t.parse::<i64>().ok()
    }
}

fn extract_quoted_strings(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' || c == '\'' {
            let quote = c;
            let mut val = String::new();
            while let Some(ch) = chars.next() {
                if ch == quote {
                    break;
                }
                if ch == '\\' {
                    if let Some(n) = chars.next() {
                        match n {
                            'n' => val.push('\n'),
                            't' => val.push('\t'),
                            '"' => val.push('"'),
                            '\\' => val.push('\\'),
                            other => {
                                val.push('\\');
                                val.push(other);
                            }
                        }
                    }
                } else {
                    val.push(ch);
                }
            }
            out.push(val);
        }
    }
    out
}

impl Settings {
    pub fn load(path: &Path) -> Settings {
        let mut s = Settings::default();
        let text = match fs::read_to_string(path) {
            Ok(t) => t,
            Err(_) => return s,
        };
        s.loaded_from = path.display().to_string();
        let mut section = String::new();
        let mut lines = text.lines().peekable();
        while let Some(raw_line) = lines.next() {
            let line = strip_toml_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_ascii_uppercase();
                continue;
            }
            let Some(eq) = line.find('=') else { continue };
            let key = line[..eq].trim().to_ascii_lowercase();
            let mut value = line[eq + 1..].trim().to_string();
            // Multi-line array (e.g. game_title = [ ... ])
            if value.starts_with('[') {
                let mut depth = value.matches('[').count() as i32 - value.matches(']').count() as i32;
                while depth > 0 {
                    if let Some(next) = lines.next() {
                        let cleaned = strip_toml_comment(next).trim();
                        depth += cleaned.matches('[').count() as i32;
                        depth -= cleaned.matches(']').count() as i32;
                        value.push(' ');
                        value.push_str(cleaned);
                    } else {
                        break;
                    }
                }
            }
            match (section.as_str(), key.as_str()) {
                ("MAIN", "game_title") => {
                    let titles = extract_quoted_strings(&value);
                    if !titles.is_empty() {
                        s.game_titles = titles;
                    }
                }
                ("DIMENSIONS", "window_aspect_ratio") => {
                    let ratio = unquote(&value);
                    let mut it = ratio.split(':');
                    if let (Some(a), Some(b)) = (it.next(), it.next()) {
                        if let (Ok(a), Ok(b)) = (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
                            if b != 0.0 && a > 0.0 {
                                s.aspect_ratio = a / b;
                            }
                        }
                    }
                }
                ("DIMENSIONS", "titlebar_height") => {
                    if let Some(v) = parse_int_value(&value) {
                        s.titlebar_height = v;
                    }
                }
                ("DIMENSIONS", "window_width_offset") => {
                    if let Some(v) = parse_int_value(&value) {
                        s.window_width_offset = v;
                    }
                }
                ("REFRESH_RATE", "reposition_refresh_rate") => {
                    if let Some(v) = parse_int_value(&value) {
                        if v > 0 {
                            s.reposition_refresh_rate = v;
                        }
                    }
                }
                ("REFRESH_RATE", "content_refresh_rate") => {
                    if let Some(v) = parse_int_value(&value) {
                        if v > 0 {
                            s.content_refresh_rate = v;
                        }
                    }
                }
                ("ADDRESSES", "battle_flag") => {
                    if let Some(v) = parse_int_value(&value) {
                        s.addr_battle_flag = v as u32;
                    }
                }
                ("ADDRESSES", "battle_context_menu") => {
                    if let Some(v) = parse_int_value(&value) {
                        s.addr_battle_context_menu = v as u32;
                    }
                }
                ("ADDRESSES", "map_id") => {
                    if let Some(v) = parse_int_value(&value) {
                        s.addr_map_id = v as u32;
                    }
                }
                ("ADDRESSES", "player_puppet") => {
                    if let Some(v) = parse_int_value(&value) {
                        s.addr_player_puppet = v as u32;
                    }
                }
                ("ADDRESSES", "enemy_puppet") => {
                    if let Some(v) = parse_int_value(&value) {
                        s.addr_enemy_puppet = v as u32;
                    }
                }
                ("ADDRESSES", "player_skills") => {
                    if let Some(v) = parse_int_value(&value) {
                        s.addr_player_skills = v as u32;
                    }
                }
                _ => {}
            }
        }
        s
    }

    pub fn hex_addr(v: u32) -> String {
        format!("0x{:X}", v)
    }
}

// ---------------------------------------------------------------------------
// UserSettings (Config/UserSettings.toml)
//
// Rebuild addition (estimated): the original helper hard-codes its geometry in
// MainWindow.Reposition. After user feedback ("add a settings option so the
// user can adjust position/indent themselves") the rebuild keeps the original
// formula as the default, and adds a small persistent settings file where the
// person can fine-tune the helper window offset and the sidebar content insets
// without rebuilding. Defaults (all zero / compact_auto=true) reproduce the
// original geometry exactly.
// ---------------------------------------------------------------------------

pub const OFFSET_LIMIT: i32 = 400;
pub const GAP_LIMIT: i32 = 120;
pub const INDENT_TOP_LIMIT: i32 = 200;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingField {
    OffsetX,
    OffsetY,
    GapLeft,
    GapRight,
    IndentTop,
}

impl SettingField {
    pub fn label_cn(self) -> &'static str {
        match self {
            SettingField::OffsetX => "水平偏移 X",
            SettingField::OffsetY => "垂直偏移 Y",
            SettingField::GapLeft => "左侧缩进",
            SettingField::GapRight => "右侧缩进",
            SettingField::IndentTop => "顶部缩进",
        }
    }

    pub fn desc_cn(self) -> &'static str {
        match self {
            SettingField::OffsetX => "助手窗口整体左右移动（负数向左，正数向右）",
            SettingField::OffsetY => "助手窗口整体上下移动（负数向上，正数向下）",
            SettingField::GapLeft => "左栏内容与游戏窗口之间的额外间距（向远离游戏方向）",
            SettingField::GapRight => "右栏内容与游戏窗口之间的额外间距（向远离游戏方向）",
            SettingField::IndentTop => "左右侧栏内容整体向下留出的额外间距",
        }
    }

    pub fn step(self) -> i32 {
        match self {
            SettingField::OffsetX | SettingField::OffsetY => 5,
            SettingField::GapLeft | SettingField::GapRight => 2,
            SettingField::IndentTop => 5,
        }
    }

    pub fn min(self) -> i32 {
        match self {
            SettingField::OffsetX | SettingField::OffsetY => -OFFSET_LIMIT,
            SettingField::GapLeft | SettingField::GapRight => 0,
            SettingField::IndentTop => 0,
        }
    }

    pub fn max(self) -> i32 {
        match self {
            SettingField::OffsetX | SettingField::OffsetY => OFFSET_LIMIT,
            SettingField::GapLeft | SettingField::GapRight => GAP_LIMIT,
            SettingField::IndentTop => INDENT_TOP_LIMIT,
        }
    }

    pub fn value(self, s: &UserSettings) -> i32 {
        match self {
            SettingField::OffsetX => s.offset_x,
            SettingField::OffsetY => s.offset_y,
            SettingField::GapLeft => s.gap_left,
            SettingField::GapRight => s.gap_right,
            SettingField::IndentTop => s.indent_top,
        }
    }

    pub fn set(self, s: &mut UserSettings, v: i32) {
        let v = v.clamp(self.min(), self.max());
        match self {
            SettingField::OffsetX => s.offset_x = v,
            SettingField::OffsetY => s.offset_y = v,
            SettingField::GapLeft => s.gap_left = v,
            SettingField::GapRight => s.gap_right = v,
            SettingField::IndentTop => s.indent_top = v,
        }
    }

    pub fn all() -> [SettingField; 5] {
        [
            SettingField::OffsetX,
            SettingField::OffsetY,
            SettingField::GapLeft,
            SettingField::GapRight,
            SettingField::IndentTop,
        ]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UserSettings {
    pub offset_x: i32,
    pub offset_y: i32,
    pub gap_left: i32,
    pub gap_right: i32,
    pub indent_top: i32,
    pub compact_auto: bool,
    pub game_dir: String,
    pub game_exe: String,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            offset_x: 0,
            offset_y: 0,
            gap_left: 0,
            gap_right: 0,
            indent_top: 0,
            compact_auto: true,
            game_dir: String::new(),
            game_exe: String::new(),
        }
    }
}

impl UserSettings {
    pub fn clamp(&mut self) {
        self.offset_x = self.offset_x.clamp(-OFFSET_LIMIT, OFFSET_LIMIT);
        self.offset_y = self.offset_y.clamp(-OFFSET_LIMIT, OFFSET_LIMIT);
        self.gap_left = self.gap_left.clamp(0, GAP_LIMIT);
        self.gap_right = self.gap_right.clamp(0, GAP_LIMIT);
        self.indent_top = self.indent_top.clamp(0, INDENT_TOP_LIMIT);
    }

    /// Adjusts one field by delta, clamped to its valid range. Returns the new value.
    pub fn adjust(&mut self, field: SettingField, delta: i32) -> i32 {
        let v = field.value(self).saturating_add(delta);
        field.set(self, v);
        field.value(self)
    }

    /// Resets position/indent tuning but keeps the remembered game directory.
    pub fn reset_geometry(&mut self) {
        self.offset_x = 0;
        self.offset_y = 0;
        self.gap_left = 0;
        self.gap_right = 0;
        self.indent_top = 0;
        self.compact_auto = true;
    }

    pub fn load(path: &Path) -> Self {
        let mut s = Self::default();
        let Ok(text) = fs::read_to_string(path) else {
            return s;
        };
        for raw_line in text.lines() {
            let line = strip_toml_comment(raw_line).trim();
            if line.is_empty() || line.starts_with('[') {
                continue;
            }
            let Some(eq) = line.find('=') else { continue };
            let key = line[..eq].trim().to_ascii_lowercase();
            let value = line[eq + 1..].trim();
            match key.as_str() {
                "offset_x" => {
                    if let Ok(v) = value.parse::<i32>() {
                        s.offset_x = v;
                    }
                }
                "offset_y" => {
                    if let Ok(v) = value.parse::<i32>() {
                        s.offset_y = v;
                    }
                }
                "gap_left" => {
                    if let Ok(v) = value.parse::<i32>() {
                        s.gap_left = v;
                    }
                }
                "gap_right" => {
                    if let Ok(v) = value.parse::<i32>() {
                        s.gap_right = v;
                    }
                }
                "indent_top" => {
                    if let Ok(v) = value.parse::<i32>() {
                        s.indent_top = v;
                    }
                }
                "compact_auto" => {
                    s.compact_auto = matches!(
                        value
                            .trim()
                            .trim_matches(|c| c == '"' || c == '\'')
                            .to_ascii_lowercase()
                            .as_str(),
                        "true" | "1" | "yes" | "on"
                    );
                }
                "game_dir" => s.game_dir = parse_quoted_value(value),
                "game_exe" => s.game_exe = parse_quoted_value(value),
                _ => {}
            }
        }
        s.clamp();
        s
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let mut out = String::new();
        out.push_str("# TPDP 战斗助手 · 用户设置（位置/缩进与游戏目录）\n");
        out.push_str("# 由程序自动保存；可删除此文件以恢复默认值。\n");
        out.push_str(&format!("offset_x = {}\n", self.offset_x));
        out.push_str(&format!("offset_y = {}\n", self.offset_y));
        out.push_str(&format!("gap_left = {}\n", self.gap_left));
        out.push_str(&format!("gap_right = {}\n", self.gap_right));
        out.push_str(&format!("indent_top = {}\n", self.indent_top));
        out.push_str(&format!("compact_auto = {}\n", self.compact_auto));
        out.push_str(&format!("game_dir = \"{}\"\n", escape_quoted(&self.game_dir)));
        out.push_str(&format!("game_exe = \"{}\"\n", escape_quoted(&self.game_exe)));
        fs::write(path, out)
    }
}

fn escape_quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

fn parse_quoted_value(v: &str) -> String {
    let t = v.trim();
    if t.is_empty() {
        return String::new();
    }
    if t.starts_with('\'') {
        if let Some(end) = t[1..].find('\'') {
            return t[1..1 + end].to_string();
        }
        return t[1..].to_string();
    }
    if t.starts_with('"') {
        let mut out = String::new();
        let mut chars = t[1..].chars();
        while let Some(c) = chars.next() {
            if c == '"' {
                break;
            }
            if c == '\\' {
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(c);
            }
        }
        return out;
    }
    t.to_string()
}

#[allow(dead_code)]
fn _keep_hex_parser_used() {
    let _ = parse_hex_u32("0x0");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_chart_matches_samples() {
        // Reimu Normal = Void / Illusion (see MECHANICS.md).
        let reimu = StyleEntry {
            id: 0,
            name: "NORMAL".into(),
            type1: Element::Void,
            type2: Some(Element::Illusion),
            ability1: String::new(),
            ability2: String::new(),
            hp: 65,
            fatk: 55,
            fdef: 55,
            satk: 50,
            sdef: 55,
            spd: 50,
        };
        assert_eq!(reimu.weak_to(), vec![Element::Illusion, Element::Sound, Element::Warped]);
        assert_eq!(reimu.resistant_to(), vec![Element::Light, Element::Fighting]);
        assert_eq!(reimu.immune_to(), vec![Element::Void, Element::Illusion]);

        // Marisa Normal = Light / Electric.
        assert_eq!(Element::Earth.attack_multiplier_against(Element::Light, Some(Element::Electric)), 2.0);
        assert_eq!(Element::Electric.attack_multiplier_against(Element::Light, Some(Element::Electric)), 0.25);
        assert_eq!(Element::Fighting.attack_multiplier_against(Element::Light, Some(Element::Electric)), 1.0);
        assert_eq!(Element::Sound.attack_multiplier_against(Element::Light, Some(Element::Electric)), 0.5);
        assert_eq!(Element::Fire.attack_multiplier_against(Element::Light, Some(Element::Electric)), 1.0);
        assert_eq!(Element::Dark.attack_multiplier_against(Element::Light, Some(Element::Electric)), 2.0);
    }

    #[test]
    fn decompiled_defaults_and_stat_formulas_match() {
        let s = Settings::default();
        assert_eq!(s.game_titles.len(), 3);
        assert_eq!(s.game_titles[0], "TPDP Shard of Dreams");
        assert_eq!(s.game_titles[1], "TPDP v1.");
        assert_eq!(s.game_titles[2], "幻想人形演舞 -梦之碎片-");
        assert!((s.aspect_ratio - 16.0 / 9.0).abs() < 1e-12);
        assert_eq!(s.titlebar_height, 40);
        assert_eq!(s.window_width_offset, 16);
        assert_eq!(s.reposition_refresh_rate, 30);
        assert_eq!(s.content_refresh_rate, 30);
        assert_eq!(s.addr_battle_flag, 0x93C0DF);
        assert_eq!(s.addr_battle_context_menu, 0x93C164);
        assert_eq!(s.addr_map_id, 0x9969BC);
        assert_eq!(s.addr_player_puppet, 0xC59FDB);
        assert_eq!(s.addr_enemy_puppet, 0xC5A510);
        assert_eq!(s.addr_player_skills, 0xC59FED);

        let toml_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Config/AppSettings.toml");
        let loaded = Settings::load(&toml_path);
        assert_eq!(loaded.titlebar_height, 40);
        assert_eq!(loaded.window_width_offset, 16);
        assert_eq!(loaded.addr_battle_flag, 9683167);
        assert_eq!(loaded.addr_battle_context_menu, 9683300);
        assert_eq!(loaded.addr_map_id, 10054076);
        assert_eq!(loaded.addr_player_puppet, 12951515);
        assert_eq!(loaded.addr_enemy_puppet, 12952848);
        assert_eq!(loaded.addr_player_skills, 12951533);

        // PageBattleMain.SetPlayerBaseStats / SetEnemyBaseStats.
        assert_eq!(stat_normalised(250, STAT_DENOM_HP), 1.0);
        assert_eq!(stat_normalised(255, STAT_DENOM_HP), 255.0 / 250.0);
        assert_eq!(stat_normalised(500, STAT_DENOM_HP), 2.0);
        assert!((stat_normalised(65, STAT_DENOM_HP) - 0.26).abs() < 1e-12);
        assert_eq!(STAT_DENOM_FATK, 165.0);
        assert_eq!(STAT_DENOM_FDEF, 205.0);
        assert_eq!(STAT_DENOM_SATK, 165.0);
        assert_eq!(STAT_DENOM_SDEF, 205.0);
        assert_eq!(STAT_DENOM_SPD, 205.0);
        assert_eq!(stat_bar_rgb(0.0), (255, 0, 0));
        assert_eq!(stat_bar_rgb(0.5), (127, 127, 32));
        assert_eq!(stat_bar_rgb(1.0), (0, 255, 64));
        // Real Puppets.xml styles reach HP 255 / FDef 255 / SDef 255: the
        // original (byte) casts wrap unchecked, matching .NET x64 output.
        assert_eq!(stat_bar_rgb(255.0 / 250.0), (251, 4, 65));
        assert_eq!(stat_bar_rgb(255.0 / 205.0), (194, 61, 79));

        // PageBattleMove.ReplaceEffectivenessImage image keys.
        assert_eq!(multiplier_icon_key(None), "blank");
        assert_eq!(multiplier_icon_key(Some(0.0)), "x0");
        assert_eq!(multiplier_icon_key(Some(0.25)), "x0.25");
        assert_eq!(multiplier_icon_key(Some(0.5)), "x0.5");
        assert_eq!(multiplier_icon_key(Some(1.0)), "x1");
        assert_eq!(multiplier_icon_key(Some(2.0)), "x2");
        assert_eq!(multiplier_icon_key(Some(4.0)), "x4");
        // Exact equality only (original ReplaceEffectivenessImage): any other
        // value is the blank icon, not a rounded bucket.
        assert_eq!(multiplier_icon_key(Some(0.75)), "blank");
        assert_eq!(multiplier_icon_key(Some(-1.0)), "blank");
        assert_eq!(multiplier_label(Some(4.0)), "×4 超克");
        assert_eq!(multiplier_label(Some(0.75)), "—");
        assert_eq!(multiplier_label(None), "—");
        // Original PageBattleMove.Loop gate: all 4 skill ids must be non-zero.
        assert!(skills_all_nonzero(&[1, 2, 3, 4]));
        assert!(!skills_all_nonzero(&[1, 0, 3, 4]));
        assert!(!skills_all_nonzero(&[0, 0, 0, 0]));

        // PageOverworld.SetMinimapImage text.
        assert_eq!(map_id_text(1), "001");
        assert_eq!(map_id_text(12), "012");
        assert_eq!(map_id_text(123), "123");
        assert_eq!(map_id_text(1234), "1234");
        assert!((refresh_interval_secs(30) - 0.033).abs() < 1e-12);
        assert!((refresh_interval_secs(30) - 33.0 / 1000.0).abs() < 1e-12);
    }

    #[test]
    fn skill_multiplier_uses_decompiled_gates() {
        let config_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Config");
        let dex = Dex::load(&config_dir).expect("load Config dex");
        let (_, marisa) = dex.resolve(2, 0).expect("Marisa Normal");
        for (i, expected) in [2.0_f64, 0.25, 0.5, 1.0].iter().enumerate() {
            let skill = dex.skill(dex.demo_skills[i]).expect("demo skill");
            assert_eq!(skill_multiplier(Some(skill), Some(marisa)), Some(*expected));
        }
        // The whole four-skill update gate: all four ids non-zero + valid enemy.
        let all = skill_multipliers_if_valid(&dex.demo_skills, Some(marisa), &dex)
            .expect("valid four-skill update");
        assert_eq!(all, [Some(2.0), Some(0.25), Some(0.5), Some(1.0)]);
        assert!(skill_multipliers_if_valid(&[dex.demo_skills[0], 0, dex.demo_skills[2], dex.demo_skills[3]], Some(marisa), &dex).is_none());
        assert!(skill_multipliers_if_valid(&dex.demo_skills, None, &dex).is_none());
        let status = dex
            .skills
            .values()
            .find(|s| s.category == Category::Status)
            .expect("a STATUS skill");
        assert_eq!(skill_multiplier(Some(status), Some(marisa)), None);
        assert_eq!(skill_multiplier(None, Some(marisa)), None);
        let damaging = dex.skills.values().find(|s| s.category.damaging()).unwrap();
        assert_eq!(skill_multiplier(Some(damaging), None), None);
    }

    #[test]
    fn user_settings_roundtrip_and_clamp() {
        let dir = std::env::temp_dir().join(format!(
            "tpdp_user_settings_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("UserSettings.toml");

        let mut s = UserSettings::default();
        assert_eq!(s.offset_x, 0);
        assert_eq!(s.gap_left, 0);
        assert!(s.compact_auto);
        assert!(s.game_dir.is_empty());

        // adjust clamps to valid ranges
        assert_eq!(s.adjust(SettingField::OffsetX, 50), 50);
        assert_eq!(s.adjust(SettingField::OffsetY, -30), -30);
        assert_eq!(s.adjust(SettingField::GapLeft, 12), 12);
        assert_eq!(s.adjust(SettingField::GapRight, 999), GAP_LIMIT);
        assert_eq!(s.adjust(SettingField::IndentTop, -5), 0);
        s.compact_auto = false;
        s.game_dir = "P:\\测试 游戏\\TPDP 4.0".to_string();
        s.game_exe = "P:\\测试 游戏\\TPDP 4.0\\SoD-Extended-CN-Final.exe".to_string();
        s.save(&path).expect("save user settings");

        let loaded = UserSettings::load(&path);
        assert_eq!(loaded, s);

        // reset keeps the remembered game directory
        let mut reset = loaded.clone();
        reset.reset_geometry();
        assert_eq!(reset.offset_x, 0);
        assert_eq!(reset.offset_y, 0);
        assert_eq!(reset.gap_left, 0);
        assert_eq!(reset.gap_right, 0);
        assert_eq!(reset.indent_top, 0);
        assert!(reset.compact_auto);
        assert_eq!(reset.game_dir, s.game_dir);
        assert_eq!(reset.game_exe, s.game_exe);

        // out-of-range values in a hand-edited file are clamped on load
        fs::write(
            &path,
            "offset_x = 9999\noffset_y = -9999\ngap_left = 500\ngap_right = -3\nindent_top = 5000\ncompact_auto = false\n",
        )
        .unwrap();
        let clamped = UserSettings::load(&path);
        assert_eq!(clamped.offset_x, OFFSET_LIMIT);
        assert_eq!(clamped.offset_y, -OFFSET_LIMIT);
        assert_eq!(clamped.gap_left, GAP_LIMIT);
        assert_eq!(clamped.gap_right, 0);
        assert_eq!(clamped.indent_top, INDENT_TOP_LIMIT);
        assert!(!clamped.compact_auto);

        // a missing file falls back to defaults
        let missing = UserSettings::load(&dir.join("does_not_exist.toml"));
        assert_eq!(missing, UserSettings::default());

        let _ = fs::remove_dir_all(&dir);
    }
}
