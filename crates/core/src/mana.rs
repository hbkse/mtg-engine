//! Colors (rule 105), mana (rule 106) and mana costs (rule 202).
//!
//! Rules embodied here:
//! - 105.1 / 106.1a / 202.2a: the five colors and their symbols {W}{U}{B}{R}{G}
//!   (`Color`); 106.1b: the six types of mana, the colors plus colorless
//!   (`ManaType`).
//! - 106.1: mana is the resource spent to pay costs; 106.2 / 107.4: mana symbols
//!   represent both mana and costs; 107.4a colored symbols, 107.4b numerals are
//!   generic mana, 107.4c {C} is colorless, 107.4d {0} is a cost of nothing (an
//!   empty `ManaCost`), 107.3a {X} is a variable cost, 107.4e hybrid
//!   (two-color and monocolored {2/W}), 107.4f Phyrexian and hybrid Phyrexian
//!   and 107.4h snow symbols.
//! - 106.4: mana is added to a pool and spent from it (`ManaPool`); 106.6:
//!   mana may carry a spending restriction, an additional effect on what it
//!   is spent on, or a delayed trigger (`ManaUnit`, `ManaRestriction`,
//!   `ManaRider`); 609.4b: mana spent "as though it were mana of any type".
//! - 118.3 / 118.3a: a mana cost is paid by removing that mana from the pool,
//!   fully or not at all (`ManaPool::pay`); 118.5 / 118.5a: a {0} cost is paid
//!   with nothing but is still a cost.
//! - 202.1 / 202.1a: the mana cost is what must be spent to cast the card;
//!   202.1b: some objects (lands) have no mana cost (`None`).
//! - 105.2 / 202.2 / 202.2b-c: an object's color comes from the colored mana
//!   symbols in its cost: none makes it colorless (105.2c), one color
//!   monocolored (105.2a), several multicolored (105.2b) (`ManaCost::colors`);
//!   202.2d: hybrid and Phyrexian symbols give each of their colors.
//! - 202.3 / 202.3e / 107.3g: mana value is the total mana in the cost, with X
//!   counted as 0 (`GameObject::mana_value_as` adds the X chosen for a spell
//!   on the stack); 202.3f: a two-color hybrid symbol counts its largest
//!   component, 1; 202.3g: a Phyrexian symbol counts 1. 202.4: additional
//!   costs (kicker, ...) aren't part of the mana cost, so they never change
//!   the mana value.
//! - 107.4e / 601.2b / 601.2f: a cost being paid may still have hybrid symbols
//!   whose halves its payer has yet to choose, and changes that wait for that
//!   choice (`ManaCost::then`).
//! - 107.1 / 107.1a: the game uses only integers.

use crate::target::ObjectFilter;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum Color {
    White,
    Blue,
    Black,
    Red,
    Green,
}

impl Color {
    pub const ALL: [Color; 5] = [
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ];

    /// Whether `names` has this color's (English) name.
    pub fn is_named_among(self, names: &[String]) -> bool {
        names
            .iter()
            .any(|n| n.eq_ignore_ascii_case(&format!("{self:?}")))
    }

    pub fn symbol(self) -> char {
        match self {
            Color::White => 'W',
            Color::Blue => 'U',
            Color::Black => 'B',
            Color::Red => 'R',
            Color::Green => 'G',
        }
    }

    pub fn from_symbol(c: char) -> Option<Color> {
        Some(match c {
            'W' => Color::White,
            'U' => Color::Blue,
            'B' => Color::Black,
            'R' => Color::Red,
            'G' => Color::Green,
            _ => return None,
        })
    }
}

/// The six types of mana (rule 106.1b): one per color plus colorless.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum ManaType {
    White,
    Blue,
    Black,
    Red,
    Green,
    Colorless,
}

impl ManaType {
    pub const ALL: [ManaType; 6] = [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
        ManaType::Colorless,
    ];

    /// The type's position in `ALL`.
    pub fn index(self) -> usize {
        match self {
            ManaType::White => 0,
            ManaType::Blue => 1,
            ManaType::Black => 2,
            ManaType::Red => 3,
            ManaType::Green => 4,
            ManaType::Colorless => 5,
        }
    }

    pub fn from_color(c: Color) -> ManaType {
        match c {
            Color::White => ManaType::White,
            Color::Blue => ManaType::Blue,
            Color::Black => ManaType::Black,
            Color::Red => ManaType::Red,
            Color::Green => ManaType::Green,
        }
    }

    pub fn color(self) -> Option<Color> {
        match self {
            ManaType::White => Some(Color::White),
            ManaType::Blue => Some(Color::Blue),
            ManaType::Black => Some(Color::Black),
            ManaType::Red => Some(Color::Red),
            ManaType::Green => Some(Color::Green),
            ManaType::Colorless => None,
        }
    }

    pub fn symbol(self) -> char {
        self.color().map(Color::symbol).unwrap_or('C')
    }
}

/// A single symbol in a mana cost (rule 107.4).
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum ManaSymbol {
    Generic(u32),
    X,
    Colored(Color),
    Colorless,
    /// Rule 107.4e: a hybrid symbol, payable with either color.
    Hybrid(Color, Color),
    /// Rule 107.4f: a Phyrexian symbol, payable with one mana of its color
    /// or 2 life (`Payment::phyrexian_life` says which).
    Phyrexian(Color),
    /// Rule 107.4e: a monocolored hybrid symbol such as {2/W}, payable with
    /// one mana of its color or two mana of any type; 202.3f: it counts 2
    /// toward mana value (its largest component).
    MonoHybrid(Color),
    /// Rule 107.4e: a hybrid symbol with a colorless half such as {C/W},
    /// payable with one colorless mana or one mana of its color; it is its
    /// color and counts 1 toward mana value (202.3f).
    ColorlessHybrid(Color),
    /// Rule 107.4f: a hybrid Phyrexian symbol such as {R/G/P}, payable with
    /// one mana of either of its colors or 2 life (`Payment::phyrexian_life`
    /// counts it with the Phyrexian symbols); it is both its colors and
    /// counts 1 toward mana value (202.3g).
    HybridPhyrexian(Color, Color),
    /// Rule 107.4h: the snow mana symbol {S}, payable with one mana of any
    /// type produced by a snow source (`ManaUnit::snow`); generic-mana
    /// reductions don't affect it. It counts 1 toward mana value.
    Snow,
    /// One mana of the value chosen for an {X} whose payment is restricted
    /// (rules 107.3, 601.2h: "spend only black and/or red mana on X"). It's
    /// generic mana (118.7a: a reduction may cut it, after the rest) that
    /// only that mana pays. Only a cost being paid has it, never a printed
    /// one.
    OfX(XMana),
}

/// Rules 107.3 / 601.2h: which mana may be spent on X: "spend only black
/// and/or red mana on X".
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct XMana {
    /// The colors allowed, in WUBRG order.
    colors: [bool; 5],
    /// "No more than one mana of each color may be spent this way."
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    one_of_each: bool,
    /// Rules 601.2f / 118.7a: a reduction cut other generic mana that it
    /// could have cut this one instead of: any mana may pay it, the other
    /// being the one left.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    or_any: bool,
}

impl From<Color> for XMana {
    /// "Spend only [color] mana on X."
    fn from(color: Color) -> XMana {
        XMana::only(&[color])
    }
}

/// Also reads the one color it was saved as before it could be several.
impl<'de> Deserialize<'de> for XMana {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Saved {
            One(Color),
            Now {
                colors: [bool; 5],
                #[serde(default)]
                one_of_each: bool,
                #[serde(default)]
                or_any: bool,
            },
        }
        Ok(match Saved::deserialize(d)? {
            Saved::One(color) => color.into(),
            Saved::Now {
                colors,
                one_of_each,
                or_any,
            } => XMana {
                colors,
                one_of_each,
                or_any,
            },
        })
    }
}

impl XMana {
    /// "Spend only [colors] mana on X."
    pub fn only(colors: &[Color]) -> XMana {
        XMana {
            colors: Color::ALL.map(|c| colors.contains(&c)),
            one_of_each: false,
            or_any: false,
        }
    }

    /// "... No more than one mana of each color may be spent this way."
    pub fn one_of_each(self) -> XMana {
        XMana {
            one_of_each: true,
            ..self
        }
    }

    /// The colors allowed, in WUBRG order.
    pub fn colors(self) -> Vec<Color> {
        Color::ALL
            .into_iter()
            .zip(self.colors)
            .filter_map(|(c, allowed)| allowed.then_some(c))
            .collect()
    }

    /// Whether at most one mana of each color may be spent.
    pub fn is_one_of_each(self) -> bool {
        self.one_of_each
    }
}

impl fmt::Display for ManaSymbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ManaSymbol::Generic(n) => write!(f, "{{{n}}}"),
            ManaSymbol::X => write!(f, "{{X}}"),
            ManaSymbol::Colored(c) => write!(f, "{{{}}}", c.symbol()),
            ManaSymbol::Hybrid(a, b) => write!(f, "{{{}/{}}}", a.symbol(), b.symbol()),
            ManaSymbol::Phyrexian(c) => write!(f, "{{{}/P}}", c.symbol()),
            ManaSymbol::MonoHybrid(c) => write!(f, "{{2/{}}}", c.symbol()),
            ManaSymbol::ColorlessHybrid(c) => write!(f, "{{C/{}}}", c.symbol()),
            ManaSymbol::HybridPhyrexian(a, b) => {
                write!(f, "{{{}/{}/P}}", a.symbol(), b.symbol())
            }
            ManaSymbol::Colorless => write!(f, "{{C}}"),
            ManaSymbol::Snow => write!(f, "{{S}}"),
            ManaSymbol::OfX(mana) => {
                let colors: Vec<String> = mana
                    .colors()
                    .iter()
                    .map(|c| c.symbol().to_string())
                    .collect();
                write!(f, "{{{}}}", colors.join("/"))
            }
        }
    }
}

impl ManaSymbol {
    /// Rules 107.4 / 107.4e-f: whether this is a mana symbol of `color` (a
    /// hybrid symbol is each of its colors, a Phyrexian symbol its color, a
    /// hybrid Phyrexian symbol both of its colors).
    pub fn is_of_color(&self, color: Color) -> bool {
        match *self {
            ManaSymbol::Colored(c)
            | ManaSymbol::Phyrexian(c)
            | ManaSymbol::MonoHybrid(c)
            | ManaSymbol::ColorlessHybrid(c) => c == color,
            ManaSymbol::Hybrid(a, b) | ManaSymbol::HybridPhyrexian(a, b) => {
                a == color || b == color
            }
            ManaSymbol::Generic(_)
            | ManaSymbol::X
            | ManaSymbol::OfX(_)
            | ManaSymbol::Colorless
            | ManaSymbol::Snow => false,
        }
    }

    /// Whether only mana of one type pays it, one of these.
    fn is_only(&self, types: &[ManaType]) -> bool {
        match self {
            ManaSymbol::Colored(c) => types.contains(&ManaType::from_color(*c)),
            ManaSymbol::Colorless => types.contains(&ManaType::Colorless),
            _ => false,
        }
    }

    /// Rules 107.4a, 107.4c, 107.4e-f: whether one mana of this type is a way
    /// to pay it that its payer may choose.
    fn may_be(&self, kind: ManaType) -> bool {
        match (kind.color(), self) {
            (Some(color), _) => self.is_of_color(color),
            (None, ManaSymbol::Colorless | ManaSymbol::ColorlessHybrid(_)) => true,
            _ => false,
        }
    }

    /// Whether it may be paid with 2 life: a Phyrexian symbol (107.4f), or
    /// for a player who may pay 2 life rather than a mana of any of `colors`,
    /// a symbol that can be paid with one (118.13: {B/R} and {2/B} for {B}).
    /// Generic mana never is, whatever mana would pay it.
    pub fn payable_with_life(&self, colors: &[Color]) -> bool {
        match self {
            ManaSymbol::Phyrexian(_) | ManaSymbol::HybridPhyrexian(..) => true,
            ManaSymbol::Colored(c) | ManaSymbol::MonoHybrid(c) => colors.contains(c),
            ManaSymbol::Hybrid(a, b) => colors.contains(a) || colors.contains(b),
            _ => false,
        }
    }

    /// Rule 107.4f: a Phyrexian or hybrid Phyrexian symbol, payable with 2
    /// life.
    pub fn is_phyrexian(&self) -> bool {
        matches!(
            self,
            ManaSymbol::Phyrexian(_) | ManaSymbol::HybridPhyrexian(..)
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("invalid mana cost {0:?}")]
pub struct ManaParseError(pub String);

/// A mana cost such as `{2}{G}{G}`. An empty cost (`{0}` or no symbols) is
/// valid and costs nothing; a *missing* cost (lands) is `Option::None` on the
/// card instead.
#[derive(
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct ManaCost {
    pub symbols: Vec<ManaSymbol>,
    /// What changes it once the halves of its hybrid symbols and its X are
    /// chosen, in order. Only a cost being paid has any, and only where that choice
    /// matters to them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub then: Vec<CostChange>,
}

/// What changes a cost once its payer has chosen a half of each of its hybrid
/// symbols, and its X (rules 107.3a, 107.4e, 601.2b): only then is the total cost determined
/// (601.2f), and part of it paid other than with their mana (702.51b).
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum CostChange {
    /// Rule 118.7a: it's this much generic mana less.
    LessGeneric(u32),
    /// Rules 118.7b-f: it's one mana of one of these types less, or this much
    /// generic mana when it has none of them.
    Less { types: Vec<ManaType>, generic: u32 },
    /// Rule 601.2f: it's this much mana at least ("each spell that would cost
    /// less than three mana to cast costs three mana to cast").
    AtLeast(u32),
    /// Rules 702.51a, 702.66a, 702.126a, 702.132a: something pays for one of
    /// its mana, generic or of one of these colors.
    PaidFor(Vec<Color>),
}

impl From<Vec<ManaSymbol>> for ManaCost {
    fn from(symbols: Vec<ManaSymbol>) -> ManaCost {
        ManaCost {
            symbols,
            then: vec![],
        }
    }
}

/// The distinct ways to pick some of `payable` (`ManaCost::life_symbols`) to
/// pay with life, fewest first, and for each number of them the one life
/// pays by default first.
pub fn life_choices(payable: &[ManaSymbol]) -> Vec<Vec<ManaSymbol>> {
    let mut all: Vec<Vec<ManaSymbol>> = vec![vec![]];
    for (i, symbol) in payable.iter().enumerate() {
        // As many of the same symbol as come before it, or none: each
        // multiset once.
        let same = payable[..i].iter().filter(|s| *s == symbol).count();
        let more: Vec<Vec<ManaSymbol>> = all
            .iter()
            .filter(|c| c.iter().filter(|s| *s == symbol).count() == same)
            .map(|c| c.iter().chain([symbol]).copied().collect())
            .collect();
        all.extend(more);
    }
    // Stable: the first `n` of `payable` were the first `n` found.
    all.sort_by_key(|c| c.len());
    all
}

impl ManaCost {
    /// Rule 609.4b: this total cost with the symbols `mana_cost` put in it
    /// payable with mana of any type; the rest of it (additional costs)
    /// stays as it is. Snow symbols ask for more than a type (107.4h).
    pub(crate) fn any_type_for(&self, mana_cost: &ManaCost) -> ManaCost {
        if !self.then.is_empty() {
            return self.any_type_once_chosen(mana_cost);
        }
        let mut symbols = self.symbols.clone();
        for symbol in &mana_cost.symbols {
            let (as_paid, anything) = match *symbol {
                ManaSymbol::Colored(_)
                | ManaSymbol::Colorless
                | ManaSymbol::Hybrid(..)
                | ManaSymbol::MonoHybrid(_)
                | ManaSymbol::ColorlessHybrid(_) => (*symbol, ManaSymbol::Generic(1)),
                // Its mana part, once the player chose not to pay life.
                ManaSymbol::Phyrexian(c) => (ManaSymbol::Colored(c), ManaSymbol::Generic(1)),
                ManaSymbol::HybridPhyrexian(a, b) => {
                    (ManaSymbol::Hybrid(a, b), ManaSymbol::Generic(1))
                }
                _ => continue,
            };
            if let Some(paid) = symbols.iter_mut().find(|s| **s == as_paid) {
                *paid = anything;
            }
        }
        ManaCost::from(symbols)
    }

    /// [`Self::any_type_for`] of a cost something changes once its halves are
    /// chosen: of the ways to pay it, one that takes the fewest mana.
    fn any_type_once_chosen(&self, mana_cost: &ManaCost) -> ManaCost {
        let of = |cost: &ManaCost, color: Color| cost.colored_requirement(color);
        let ways = self.hybrid_choices().into_iter().map(|way| {
            let mut left = way.clone();
            for color in Color::ALL {
                // A {G} chosen for one of its hybrid symbols too.
                let chosen = of(&way, color).saturating_sub(of(self, color));
                for _ in 0..of(mana_cost, color) + chosen {
                    left = left.any_type_for(&ManaCost::from(vec![ManaSymbol::Colored(color)]));
                }
            }
            for _ in 0..mana_cost.colorless_requirement() {
                left = left.any_type_for(&ManaCost::from(vec![ManaSymbol::Colorless]));
            }
            left
        });
        let fewest = |way: &ManaCost| (way.mana_value(), way.mana_value() - way.generic());
        ways.min_by_key(fewest).unwrap_or_default()
    }

    /// Rules 107.3 / 601.2h: the cost with each X replaced by the `x` mana
    /// chosen for it, which only `mana` pays ("spend only black mana on X").
    /// An X of 0 stays, so the cost still contains {X} (106.6).
    pub fn with_x_paid_in(&self, mana: XMana, x: u32) -> ManaCost {
        let symbols = self
            .symbols
            .iter()
            .flat_map(|sym| match sym {
                ManaSymbol::X if x > 0 => vec![ManaSymbol::OfX(mana); x as usize],
                other => vec![*other],
            })
            .collect();
        ManaCost {
            symbols,
            then: self.then.clone(),
        }
    }

    /// Rule 601.2h: this cost as only mana of `color` pays it, its {X} the
    /// `x` chosen ("spend only mana of the chosen color to activate this
    /// ability"); `None` when that can't be: it costs mana and there's no
    /// color, or a symbol asks for other mana.
    pub(crate) fn paid_only_with(&self, color: Option<Color>, x: u32) -> Option<ManaCost> {
        if !self.then.is_empty() {
            let ways = self.hybrid_choices().into_iter();
            let ways = ways.filter_map(|way| way.paid_only_with(color, x));
            return ways.min_by_key(ManaCost::mana_value);
        }
        let mut symbols = vec![];
        for symbol in &self.symbols {
            let n = match symbol {
                ManaSymbol::Generic(n) => *n,
                ManaSymbol::X => x,
                ManaSymbol::MonoHybrid(c) if Some(*c) != color => 2,
                // (Life still pays for it, 107.4f.)
                ManaSymbol::Phyrexian(c) if Some(*c) == color => {
                    symbols.push(*symbol);
                    0
                }
                other => {
                    if !color.is_some_and(|c| other.is_of_color(c)) {
                        return None;
                    }
                    1
                }
            };
            if n > 0 {
                symbols.extend(vec![ManaSymbol::Colored(color?); n as usize]);
            }
        }
        Some(ManaCost::from(symbols))
    }

    /// Rules 107.3 / 601.2h: this cost, the mana of its X (whose payment is
    /// restricted, `ManaSymbol::OfX`) being of these colors, one for each
    /// mana of it; `None` when that's another number of them, or a color the
    /// restriction doesn't allow (or, when it allows one of each, twice).
    /// Fewer colors than that leave mana of it that a reduction could have
    /// cut (`XMana::or_any`) to be paid with any.
    pub fn with_x_colors(&self, colors: &[Color]) -> Option<ManaCost> {
        let of_x = |s: &&ManaSymbol| matches!(s, ManaSymbol::OfX(_));
        let more = self.symbols.iter().filter(of_x).count();
        let mut cost = self.x_left_to_any(more.saturating_sub(colors.len()) as u32)?;
        let mut left = colors.iter().enumerate();
        for symbol in &mut cost.symbols {
            if let ManaSymbol::OfX(mana) = symbol {
                let (i, color) = left.next()?;
                if !mana.colors().contains(color)
                    || (mana.one_of_each && colors[..i].contains(color))
                {
                    return None;
                }
                *mana = XMana::only(&[*color]);
            }
        }
        left.next().is_none().then_some(cost)
    }

    /// Rules 601.2f / 118.7a: this cost where a reduction cut this much of
    /// the mana for the X instead of other generic mana; `None` if it
    /// couldn't have (`XMana::or_any`).
    fn x_left_to_any(&self, mut n: u32) -> Option<ManaCost> {
        let mut cost = self.clone();
        for symbol in &mut cost.symbols {
            if let ManaSymbol::OfX(XMana { or_any: true, .. }) = symbol
                && n > 0
            {
                *symbol = ManaSymbol::Generic(1);
                n -= 1;
            }
        }
        (n == 0).then_some(cost)
    }

    /// This cost as it's paid with this X: the number in place of the {X},
    /// one number for all its generic mana.
    pub fn with_x(&self, x: u32) -> ManaCost {
        let numbers = |s: &ManaSymbol| match s {
            ManaSymbol::X => Some(x),
            ManaSymbol::Generic(n) => Some(*n),
            _ => None,
        };
        let generic: u32 = self.symbols.iter().filter_map(numbers).sum();
        let rest = self.symbols.iter().filter(|s| numbers(s).is_none());
        let number = (generic > 0).then_some(ManaSymbol::Generic(generic));
        ManaCost {
            symbols: number.into_iter().chain(rest.copied()).collect(),
            then: self.then.clone(),
        }
    }

    /// Rules 106.6 / 107.3: whether it contains {X}, also once the value
    /// chosen has replaced it.
    pub fn contains_x(&self) -> bool {
        self.symbols
            .iter()
            .any(|s| matches!(s, ManaSymbol::X | ManaSymbol::OfX(_)))
    }

    pub fn parse(text: &str) -> Result<ManaCost, ManaParseError> {
        let mut symbols = Vec::new();
        let mut rest = text.trim();
        while !rest.is_empty() {
            let Some(stripped) = rest.strip_prefix('{') else {
                return Err(ManaParseError(text.to_string()));
            };
            let Some(end) = stripped.find('}') else {
                return Err(ManaParseError(text.to_string()));
            };
            let sym = &stripped[..end];
            rest = &stripped[end + 1..];
            let symbol = match sym {
                "X" => ManaSymbol::X,
                "C" => ManaSymbol::Colorless,
                // Rule 107.4h.
                "S" => ManaSymbol::Snow,
                s if s.chars().all(|c| c.is_ascii_digit()) => {
                    let n: u32 = s.parse().map_err(|_| ManaParseError(text.to_string()))?;
                    if n == 0 {
                        continue;
                    }
                    ManaSymbol::Generic(n)
                }
                // Rule 107.4f: {W/P}, and the hybrid Phyrexian {R/G/P}.
                s if s.ends_with("/P") => {
                    let colors: Vec<Option<Color>> = s[..s.len() - 2]
                        .split('/')
                        .map(|part| {
                            let mut chars = part.chars();
                            match (chars.next(), chars.next()) {
                                (Some(c), None) => Color::from_symbol(c),
                                _ => None,
                            }
                        })
                        .collect();
                    match colors.as_slice() {
                        [Some(c)] => ManaSymbol::Phyrexian(*c),
                        [Some(a), Some(b)] if a != b => ManaSymbol::HybridPhyrexian(*a, *b),
                        _ => return Err(ManaParseError(text.to_string())),
                    }
                }
                s if s.starts_with("2/") => match s.chars().nth(2).and_then(Color::from_symbol) {
                    Some(c) if s.len() == 3 => ManaSymbol::MonoHybrid(c),
                    _ => return Err(ManaParseError(text.to_string())),
                },
                s if s.starts_with("C/") => match s.chars().nth(2).and_then(Color::from_symbol) {
                    Some(c) if s.len() == 3 => ManaSymbol::ColorlessHybrid(c),
                    _ => return Err(ManaParseError(text.to_string())),
                },
                s => {
                    let mut chars = s.chars();
                    match (
                        chars.next().and_then(Color::from_symbol),
                        chars.next(),
                        chars.next().and_then(Color::from_symbol),
                        chars.next(),
                    ) {
                        (Some(c), None, _, _) => ManaSymbol::Colored(c),
                        (Some(a), Some('/'), Some(b), None) => ManaSymbol::Hybrid(a, b),
                        _ => return Err(ManaParseError(text.to_string())),
                    }
                }
            };
            symbols.push(symbol);
        }
        Ok(ManaCost::from(symbols))
    }

    /// Rule 202.3: total amount of mana in the cost, with X counted as 0. Of
    /// a cost being paid, the most that any way to pay it takes.
    pub fn mana_value(&self) -> u32 {
        if !self.then.is_empty() {
            let ways = self.hybrid_choices();
            return ways.iter().map(ManaCost::mana_value).max().unwrap_or(0);
        }
        self.symbols
            .iter()
            .map(|s| match s {
                ManaSymbol::Generic(n) => *n,
                ManaSymbol::X => 0,
                ManaSymbol::MonoHybrid(_) => 2,
                ManaSymbol::Colored(_)
                | ManaSymbol::Colorless
                | ManaSymbol::Snow
                | ManaSymbol::OfX(_)
                | ManaSymbol::Hybrid(..)
                | ManaSymbol::ColorlessHybrid(_)
                | ManaSymbol::HybridPhyrexian(..)
                | ManaSymbol::Phyrexian(_) => 1,
            })
            .sum()
    }

    /// Distinct colors in the cost, in WUBRG order (rule 202.2).
    pub fn colors(&self) -> Vec<Color> {
        Color::ALL
            .into_iter()
            .filter(|c| {
                self.symbols.iter().any(|s| match s {
                    ManaSymbol::Colored(x)
                    | ManaSymbol::Phyrexian(x)
                    | ManaSymbol::MonoHybrid(x)
                    | ManaSymbol::ColorlessHybrid(x) => x == c,
                    ManaSymbol::Hybrid(a, b) | ManaSymbol::HybridPhyrexian(a, b) => {
                        a == c || b == c
                    }
                    _ => false,
                })
            })
            .collect()
    }

    /// Rule 601.2b: every way to pay it: each choice of a half for each
    /// hybrid symbol, with what then changes the cost, and, for an X paid
    /// with no more than one mana of each color, which colors (601.2h; what
    /// more there is of that X stays, unpayable).
    /// Phyrexian symbols that reach the pool are paid with their color
    /// (107.4f; the ones paid with life were removed by `without_symbols`),
    /// hybrid Phyrexian ones with either of their colors, like a hybrid
    /// symbol.
    fn hybrid_choices(&self) -> Vec<ManaCost> {
        let ways = self.ways();
        let of_x = |cost: &ManaCost| -> Vec<usize> {
            (0..cost.symbols.len())
                .filter(|i| matches!(cost.symbols[*i], ManaSymbol::OfX(m) if m.one_of_each))
                .collect()
        };
        if of_x(self).is_empty() {
            return ways;
        }
        let colors_for_x = |cost: &ManaCost| -> Vec<ManaCost> {
            let of_x = of_x(cost);
            let Some(ManaSymbol::OfX(mana)) = of_x.first().map(|i| cost.symbols[*i]) else {
                return vec![cost.clone()];
            };
            let colors = mana.colors();
            let n = of_x.len().min(colors.len());
            (0u32..1 << colors.len())
                .filter(|set| set.count_ones() as usize == n)
                .map(|set| {
                    let mut cost = cost.clone();
                    let chosen = (0..colors.len()).filter(|i| set & (1 << i) != 0);
                    for (at, color) in of_x.iter().zip(chosen) {
                        cost.symbols[*at] = ManaSymbol::OfX(XMana::only(&[colors[color]]));
                    }
                    cost
                })
                .collect()
        };
        let any = |cost: &ManaCost| -> Vec<ManaCost> {
            let most = of_x(cost).len() as u32;
            (0..=most).map_while(|n| cost.x_left_to_any(n)).collect()
        };
        let ways = ways.iter().flat_map(any);
        ways.flat_map(|way| colors_for_x(&way)).collect()
    }

    /// Rule 601.2b: every choice of a half for each hybrid symbol, with what
    /// then changes the cost: those that take the fewest mana first. None if
    /// more is paid for than there is (`CostChange::PaidFor`).
    fn ways(&self) -> Vec<ManaCost> {
        let mut unchanged = ManaCost::from(self.symbols.clone());
        for sym in &mut unchanged.symbols {
            if let ManaSymbol::HybridPhyrexian(a, b) = *sym {
                *sym = ManaSymbol::Hybrid(a, b);
            }
        }
        let mut ways = changed_by(unchanged.hybrid_choices_of_hybrids(), &self.then);
        if !self.then.is_empty() {
            ways.sort_by_key(ManaCost::mana_value);
        }
        ways
    }

    /// This cost, whose halves are chosen, after `change`: each way it may go.
    /// (A symbol of two colors that may still be either is paid for by
    /// something of one of them.)
    fn changed(&self, change: &CostChange) -> Vec<ManaCost> {
        let mut generic = self.clone();
        let without_one = |of: &dyn Fn(&ManaSymbol) -> bool| -> Vec<ManaCost> {
            let each = |(i, symbol)| !self.symbols[..i].contains(symbol) && of(symbol);
            let found = self.symbols.iter().enumerate().filter(|s| each(*s));
            found
                .map(|(_, symbol)| self.without_symbols(&[*symbol]))
                .collect()
        };
        match change {
            CostChange::LessGeneric(n) => {
                generic.take_generic(*n);
                vec![generic]
            }
            CostChange::Less { types, generic: n } => {
                let mut ways = without_one(&|s| s.is_only(types));
                // Rule 118.7e: a {2/G} may take the {2} instead.
                if ways.is_empty() || *n > 1 {
                    generic.take_generic(*n);
                    ways.push(generic);
                }
                ways
            }
            CostChange::AtLeast(n) => {
                generic.add_generic(n.saturating_sub(self.mana_value()));
                vec![generic]
            }
            CostChange::PaidFor(colors) => {
                let mut ways = without_one(&|s| colors.iter().any(|c| s.is_of_color(*c)));
                if generic.take_generic(1) == 0 {
                    ways.push(generic);
                }
                ways
            }
        }
    }

    /// Takes this much generic mana off its symbols: the mana anything pays
    /// first, then the mana for an X whose payment is restricted. (As much of
    /// that as could have been taken instead of the first may then be paid
    /// with anything, `XMana::or_any`.) Returns how much more there is to
    /// take.
    fn take_generic(&mut self, mut n: u32) -> u32 {
        let before = n;
        for symbol in &mut self.symbols {
            if let ManaSymbol::Generic(mana) = symbol {
                let cut = n.min(*mana);
                *mana -= cut;
                n -= cut;
            }
        }
        let mut instead = before - n;
        // Those only its own mana pays first.
        for any in [false, true] {
            self.symbols.retain(|symbol| match symbol {
                ManaSymbol::Generic(0) => false,
                ManaSymbol::OfX(mana) if n > 0 && mana.or_any == any => {
                    n -= 1;
                    false
                }
                _ => true,
            });
        }
        for symbol in &mut self.symbols {
            if let ManaSymbol::OfX(mana @ XMana { or_any: false, .. }) = symbol
                && instead > 0
            {
                mana.or_any = true;
                instead -= 1;
            }
        }
        n
    }

    /// Rule 118.7: this much more generic mana.
    pub(crate) fn add_generic(&mut self, more: u32) {
        if more == 0 {
            return;
        }
        match self.symbols.iter_mut().find_map(|symbol| match symbol {
            ManaSymbol::Generic(n) => Some(n),
            _ => None,
        }) {
            Some(n) => *n += more,
            None => self.symbols.insert(0, ManaSymbol::Generic(more)),
        }
    }

    /// Rule 118.7a: this much generic mana less: what there is of it, and the
    /// rest off the {2} chosen for a monocolored hybrid symbol, or the number
    /// chosen for {X} (107.3b).
    pub(crate) fn less_generic(&mut self, n: u32) {
        let left = self.take_generic(n);
        if left > 0 && (self.has_monocolored_hybrid() || self.x_count() > 0) {
            self.reduced_once_chosen(CostChange::LessGeneric(left));
        }
    }

    /// Rules 118.7b-g: reduced by this mana. Each of its symbols takes one
    /// mana of its type, a hybrid one of either of its types, and generic
    /// mana where the cost has none of those; not with `colored_only` ("this
    /// effect reduces only the amount of colored mana you pay").
    pub(crate) fn less_mana(&mut self, reduction: &ManaCost, colored_only: bool) {
        let colored = |colors: &[Color]| colors.iter().map(|c| ManaType::from_color(*c)).collect();
        for symbol in &reduction.symbols {
            let (types, generic): (Vec<ManaType>, u32) = match symbol {
                ManaSymbol::Generic(n) => (vec![], *n),
                ManaSymbol::Snow => (vec![], 1),
                ManaSymbol::Colored(c) | ManaSymbol::Phyrexian(c) => (colored(&[*c]), 1),
                ManaSymbol::Hybrid(a, b) | ManaSymbol::HybridPhyrexian(a, b) => {
                    (colored(&[*a, *b]), 1)
                }
                ManaSymbol::MonoHybrid(c) => (colored(&[*c]), 2),
                ManaSymbol::Colorless => (vec![ManaType::Colorless], 1),
                ManaSymbol::ColorlessHybrid(c) => {
                    (vec![ManaType::from_color(*c), ManaType::Colorless], 1)
                }
                ManaSymbol::X | ManaSymbol::OfX(_) => continue,
            };
            if types.is_empty() {
                self.less_generic(generic);
            } else {
                self.less_one_of(types, if colored_only { 0 } else { generic });
            }
        }
    }

    fn less_one_of(&mut self, types: Vec<ManaType>, generic: u32) {
        let mut there: Vec<ManaSymbol> = vec![];
        for symbol in self.symbols.iter().filter(|s| s.is_only(&types)) {
            if !there.contains(symbol) {
                there.push(*symbol);
            }
        }
        let could_be = self
            .symbols
            .iter()
            .any(|s| !s.is_only(&types) && types.iter().any(|kind| s.may_be(*kind)));
        match there.as_slice() {
            // It's there whatever is chosen for the others.
            [one] if generic < 2 && (types.len() == 1 || !could_be) => {
                *self = self.without_symbols(&[*one]);
            }
            [] if !could_be => self.less_generic(generic),
            _ => self.reduced_once_chosen(CostChange::Less { types, generic }),
        }
    }

    /// Rule 601.2f: reductions come before what sets the least it costs, and
    /// before anything pays for it.
    fn reduced_once_chosen(&mut self, less: CostChange) {
        let reduces = |change: &CostChange| {
            matches!(change, CostChange::LessGeneric(_) | CostChange::Less { .. })
        };
        let reductions = self.then.iter().take_while(|change| reduces(change));
        let at = reductions.count();
        self.then.insert(at, less);
    }

    /// Rule 601.2f: this much mana at least, however it's paid.
    pub(crate) fn at_least(&mut self, n: u32) {
        self.then.push(CostChange::AtLeast(n));
    }

    /// The rest of it once each of `payers` pays for one of its mana, generic
    /// mana or mana of one of these colors: a creature tapped for convoke
    /// (rule 702.51a) has its colors, a card exiled for delve (702.66a) none.
    /// `None` when that's more than there is to pay for.
    pub(crate) fn paid_for_by(&self, payers: Vec<Vec<Color>>) -> Option<ManaCost> {
        let mut cost = self.clone();
        let paid = payers.into_iter().map(CostChange::PaidFor);
        cost.then.extend(paid);
        (!cost.ways().is_empty()).then(|| cost.settled())
    }

    /// This cost with what changes it done, if that leaves one cost whichever
    /// halves its payer chooses (and once X is chosen).
    pub(crate) fn settled(&self) -> ManaCost {
        let waits = |change: &CostChange| matches!(change, CostChange::Less { .. });
        if self.x_count() > 0 || self.has_monocolored_hybrid() || self.then.iter().any(waits) {
            return self.clone();
        }
        let unchanged = ManaCost::from(self.symbols.clone());
        match changed_by(vec![unchanged], &self.then).as_slice() {
            [only] => only.clone(),
            _ => self.clone(),
        }
    }

    fn has_monocolored_hybrid(&self) -> bool {
        let is = |s: &ManaSymbol| matches!(s, ManaSymbol::MonoHybrid(_));
        self.symbols.iter().any(is)
    }

    /// The most generic mana any way to pay it has.
    pub(crate) fn most_generic(&self) -> u32 {
        let ways = self.ways();
        ways.iter().map(ManaCost::generic).max().unwrap_or(0)
    }

    fn hybrid_choices_of_hybrids(&self) -> Vec<ManaCost> {
        let positions: Vec<usize> = self
            .symbols
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                matches!(
                    s,
                    ManaSymbol::Hybrid(..)
                        | ManaSymbol::MonoHybrid(_)
                        | ManaSymbol::ColorlessHybrid(_)
                )
            })
            .map(|(i, _)| i)
            .collect();
        (0..(1u32 << positions.len()))
            .map(|mask| {
                let mut c = self.clone();
                for (bit, i) in positions.iter().enumerate() {
                    let first = mask & (1 << bit) == 0;
                    match c.symbols[*i] {
                        ManaSymbol::Hybrid(a, b) => {
                            c.symbols[*i] = ManaSymbol::Colored(if first { a } else { b });
                        }
                        // Rule 107.4e: one mana of its color, or two generic.
                        ManaSymbol::MonoHybrid(color) => {
                            c.symbols[*i] = if first {
                                ManaSymbol::Colored(color)
                            } else {
                                ManaSymbol::Generic(2)
                            };
                        }
                        ManaSymbol::ColorlessHybrid(color) => {
                            c.symbols[*i] = if first {
                                ManaSymbol::Colored(color)
                            } else {
                                ManaSymbol::Colorless
                            };
                        }
                        _ => {}
                    }
                }
                for sym in &mut c.symbols {
                    if let ManaSymbol::Phyrexian(color) = *sym {
                        *sym = ManaSymbol::Colored(color);
                    }
                }
                c
            })
            .collect()
    }

    /// Whether it takes as many mana as `other` and asks for less of them to
    /// be of some type: then what pays the other pays it too.
    fn asks_less_than(&self, other: &ManaCost) -> bool {
        let typed = |cost: &ManaCost| -> Vec<ManaSymbol> {
            let mut symbols = cost.symbols.clone();
            symbols.retain(|s| !matches!(s, ManaSymbol::Generic(_)));
            symbols
        };
        let mut theirs = typed(other);
        let among_theirs = typed(self).iter().all(|symbol| {
            let at = theirs.iter().position(|s| s == symbol);
            at.map(|i| theirs.swap_remove(i)).is_some()
        });
        among_theirs && !theirs.is_empty() && self.mana_value() == other.mana_value()
    }

    /// The number of Phyrexian symbols, hybrid Phyrexian ones included
    /// (rule 107.4f: each may be paid with 2 life).
    pub fn phyrexian_count(&self) -> u32 {
        self.symbols.iter().filter(|s| s.is_phyrexian()).count() as u32
    }

    /// Rules 107.4f / 118.13: its symbols that may each be paid with 2 life:
    /// the Phyrexian ones, and those that can be paid with a mana of one of
    /// `colors` ("for each {B} in a cost, you may pay 2 life rather than pay
    /// that mana"). In the order life pays them when the payment doesn't say
    /// (`Payment::life_for`): the plain colored symbols first, which only
    /// mana of their color would pay, then the others as printed.
    pub fn life_symbols(&self, colors: &[Color]) -> Vec<ManaSymbol> {
        let mut payable: Vec<ManaSymbol> = self
            .symbols
            .iter()
            .filter(|s| s.payable_with_life(colors))
            .copied()
            .collect();
        payable.sort_by_key(|s| !matches!(s, ManaSymbol::Colored(_)));
        payable
    }

    /// This cost without `symbols` (each once), for paying them with life
    /// instead of mana (rule 107.4f).
    pub fn without_symbols(&self, symbols: &[ManaSymbol]) -> ManaCost {
        let mut rest = self.clone();
        for paid in symbols {
            if let Some(i) = rest.symbols.iter().position(|s| s == paid) {
                rest.symbols.remove(i);
            }
        }
        rest
    }

    pub fn x_count(&self) -> u32 {
        self.symbols
            .iter()
            .filter(|s| matches!(s, ManaSymbol::X))
            .count() as u32
    }

    /// Its generic mana (rule 107.4b), what's chosen for an X included
    /// (`ManaSymbol::OfX`).
    pub fn generic(&self) -> u32 {
        self.symbols
            .iter()
            .map(|s| match s {
                ManaSymbol::Generic(n) => *n,
                ManaSymbol::OfX(_) => 1,
                _ => 0,
            })
            .sum()
    }

    pub(crate) fn colored_requirement(&self, color: Color) -> u32 {
        self.symbols
            .iter()
            .filter(|s| **s == ManaSymbol::Colored(color))
            .count() as u32
    }

    /// Rule 107.4h: the number of {S} symbols.
    pub fn snow_requirement(&self) -> u32 {
        self.symbols
            .iter()
            .filter(|s| matches!(s, ManaSymbol::Snow))
            .count() as u32
    }

    /// Rule 107.4c: whether the cost has a colorless mana symbol {C}.
    pub fn has_colorless_symbol(&self) -> bool {
        self.colorless_requirement() > 0
    }

    pub(crate) fn colorless_requirement(&self) -> u32 {
        self.symbols
            .iter()
            .filter(|s| matches!(s, ManaSymbol::Colorless))
            .count() as u32
    }
}

impl FromStr for ManaCost {
    type Err = ManaParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        ManaCost::parse(s)
    }
}

/// These costs after `changes`, in order: each way that may go, but for one
/// that whatever pays it pays another as well.
fn changed_by(mut ways: Vec<ManaCost>, changes: &[CostChange]) -> Vec<ManaCost> {
    for change in changes {
        let mut next: Vec<ManaCost> = vec![];
        for way in ways.iter().flat_map(|way| way.changed(change)) {
            if !next.contains(&way) {
                next.push(way);
            }
        }
        // (A reduction to come may take the {G} of one way and not the {1} of
        // another.)
        if matches!(change, CostChange::PaidFor(_)) {
            let all = next.clone();
            next.retain(|way| !all.iter().any(|other| other.asks_less_than(way)));
        }
        ways = next;
    }
    ways
}

impl fmt::Display for ManaCost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.then.is_empty() {
            return f.write_str(&self.with_changes_in_words());
        }
        if self.symbols.is_empty() {
            return write!(f, "{{0}}");
        }
        for s in &self.symbols {
            write!(f, "{s}")?;
        }
        Ok(())
    }
}

impl ManaCost {
    /// "{2/G}{2/U} less {1}".
    fn with_changes_in_words(&self) -> String {
        let less = |cost: String, less: &mut ManaCost| match std::mem::take(less) {
            none if none.symbols.is_empty() => cost,
            less => crate::i18n::tr!("mana-cost-less", cost = cost, less = less.to_string()),
        };
        let mut cost = ManaCost::from(self.symbols.clone()).to_string();
        let mut off = ManaCost::default();
        for change in &self.then {
            match change {
                CostChange::LessGeneric(n) => off.add_generic(*n),
                CostChange::PaidFor(_) => off.add_generic(1),
                CostChange::Less { types, generic } => off.symbols.push(one_of(types, *generic)),
                CostChange::AtLeast(n) => {
                    cost = less(cost, &mut off);
                    let least = ManaSymbol::Generic(*n).to_string();
                    cost = crate::i18n::tr!("mana-cost-at-least", cost = cost, least = least);
                }
            }
        }
        less(cost, &mut off)
    }
}

/// The symbol a reduction by one mana of these types was written as
/// ([`ManaCost::less_mana`]).
fn one_of(types: &[ManaType], generic: u32) -> ManaSymbol {
    let colors: Vec<Color> = types.iter().filter_map(|kind| kind.color()).collect();
    let colorless = types.contains(&ManaType::Colorless);
    match colors.as_slice() {
        [] => ManaSymbol::Colorless,
        [color, ..] if colorless => ManaSymbol::ColorlessHybrid(*color),
        [color] if generic > 1 => ManaSymbol::MonoHybrid(*color),
        [color] => ManaSymbol::Colored(*color),
        [a, b, ..] => ManaSymbol::Hybrid(*a, *b),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum ManaShortfall {
    Type {
        kind: ManaType,
        needed: u32,
    },
    Generic(u32),
    /// Rule 107.4h: mana from snow sources short for {S}.
    Snow(u32),
    /// Rule 601.2h: mana that may be spent on X short for it.
    X(u32),
    /// Rule 107.4e: no choice of halves pays these hybrid symbols, though
    /// the rest of the cost alone can be paid.
    Hybrid(Vec<ManaSymbol>),
}

impl ManaShortfall {
    /// The shortfall as a message (`i18n/en/errors.ftl`).
    pub fn message(&self) -> crate::i18n::Message {
        use crate::i18n::msg;
        match self {
            ManaShortfall::Type { kind, needed } => msg!(
                "errors-mana-short-of-type",
                needed = *needed,
                kind = match kind {
                    ManaType::White => msg!("color-white"),
                    ManaType::Blue => msg!("color-blue"),
                    ManaType::Black => msg!("color-black"),
                    ManaType::Red => msg!("color-red"),
                    ManaType::Green => msg!("color-green"),
                    ManaType::Colorless => msg!("color-colorless"),
                }
            ),
            ManaShortfall::Generic(n) => msg!("errors-mana-short-generic", needed = *n),
            ManaShortfall::Snow(n) => msg!("errors-mana-short-snow", needed = *n),
            ManaShortfall::X(n) => msg!("errors-mana-short-x", needed = *n),
            ManaShortfall::Hybrid(symbols) => msg!(
                "errors-mana-short-hybrid",
                symbols = ManaCost::from(symbols.clone()).to_string()
            ),
        }
    }
}

impl fmt::Display for ManaShortfall {
    /// The shortfall in words.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message().render())
    }
}

impl std::error::Error for ManaShortfall {}

/// Why an explicit choice of pool mana can't pay a cost.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum ManaChoiceError {
    NoSuchUnit(usize),
    Unusable(usize),
    WrongAmount { chosen: u32, needed: u32 },
    Shortfall(ManaShortfall),
}

impl ManaChoiceError {
    /// The error as a message (`i18n/en/errors.ftl`).
    pub fn message(&self) -> crate::i18n::Message {
        use crate::i18n::msg;
        match self {
            ManaChoiceError::NoSuchUnit(i) => msg!("errors-mana-no-such-unit", position = *i),
            ManaChoiceError::Unusable(i) => msg!("errors-mana-unusable", position = *i),
            ManaChoiceError::WrongAmount { chosen, needed } => msg!(
                "errors-mana-wrong-amount",
                chosen = *chosen,
                needed = *needed
            ),
            ManaChoiceError::Shortfall(s) => {
                msg!("errors-mana-chosen-short", shortfall = s.message())
            }
        }
    }
}

impl fmt::Display for ManaChoiceError {
    /// The error in words.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message().render())
    }
}

impl std::error::Error for ManaChoiceError {}

/// Rule 106.6: "Spend this mana only to cast [spells] / to activate an
/// ability of [sources]". Mana with a restriction can be spent only on a
/// spell matching `spells`, an ability whose source matches `abilities_of`,
/// or, when `other_costs`, any other cost (a restriction phrased as "can't
/// be spent to cast [spells]" leaves the rest allowed).
#[derive(
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct ManaRestriction {
    pub spells: Option<ObjectFilter>,
    /// Judged in the filter's own zone (rule 109.2): "abilities of
    /// creatures" is `ObjectFilter::creature()` (on the battlefield), "of
    /// creature sources" or "abilities" `ObjectFilter::in_zone(FilterZone::Any)`.
    pub abilities_of: Option<ObjectFilter>,
    #[serde(default)]
    pub other_costs: bool,
    /// "[...] or activate equip abilities" (rule 702.6a): any equip ability,
    /// whatever its source (an Equipment's other abilities don't qualify).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub equip_abilities: bool,
    /// "Spend this mana only to activate power-up abilities" (rules 106.6,
    /// 702.193a): any power-up ability, whatever its source (its source's
    /// other abilities don't qualify).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub power_up_abilities: bool,
    /// "[...] unlock a door" / "turn a permanent face up" (rules 116.2m,
    /// 116.2b): the special actions whose costs it may pay.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub special_actions: Vec<SpecialActionKind>,
    /// "This mana can't be spent to pay generic mana costs" (rule 106.6):
    /// it pays only colored or colorless symbols, never a generic one (an
    /// {X}, a number, the generic half of a {2/W}).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub not_generic: bool,
    /// "[...] or to gain a Class level" (rules 106.6, 717.2a): the
    /// level-up abilities of Classes (`mechanics::class::is_level_up`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub class_levels: bool,
    /// "[...] or pay a cost that contains {C}" (rules 106.6, 107.4c): any
    /// cost whose mana has a colorless symbol {C}, all of that mana (its
    /// generic part too), whatever it's paid for.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub costs_with_colorless_symbol: bool,
    /// "Spend this mana only on costs that contain {X}" (rules 106.6,
    /// 107.3): any cost whose mana has an {X} symbol (a spell's total cost,
    /// an activation cost, a cost paid while resolving), all of that mana,
    /// whatever X is (0 included), whatever it's paid for.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub costs_with_x: bool,
    /// "Spend this mana only to pay cumulative upkeep costs" (rules 106.6,
    /// 702.24a): the mana of a cumulative upkeep cost, paid as that ability
    /// resolves.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cumulative_upkeep: bool,
    /// "Spend this mana only to cast spells", said of mana that may have a
    /// restriction of its own (rule 106.6): whatever cost the others would
    /// let it pay, only a spell's (`ManaRestriction::for_spells_only`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub spells_only: bool,
}

impl ManaRestriction {
    /// "Spend this mana only to cast spells" (rule 106.6), on top of the
    /// restriction the mana has already, if any.
    pub fn for_spells_only(own: Option<ManaRestriction>) -> ManaRestriction {
        ManaRestriction {
            spells_only: true,
            ..own.unwrap_or(ManaRestriction {
                spells: Some(ObjectFilter::in_zone(crate::target::FilterZone::Any)),
                ..ManaRestriction::default()
            })
        }
    }

    /// "This mana can't be spent to pay generic mana costs" (rule 106.6):
    /// anything may be paid with it but generic mana.
    pub fn not_for_generic_costs() -> ManaRestriction {
        ManaRestriction {
            spells: Some(ObjectFilter::in_zone(crate::target::FilterZone::Any)),
            abilities_of: Some(ObjectFilter::in_zone(crate::target::FilterZone::Any)),
            other_costs: true,
            equip_abilities: true,
            power_up_abilities: true,
            special_actions: vec![
                SpecialActionKind::UnlockDoor,
                SpecialActionKind::TurnFaceUp,
                SpecialActionKind::Foretell,
                SpecialActionKind::Companion,
            ],
            not_generic: true,
            class_levels: true,
            costs_with_colorless_symbol: false,
            costs_with_x: false,
            cumulative_upkeep: false,
            spells_only: false,
        }
    }

    /// "Spend this mana only on costs that contain {X}" (rules 106.6,
    /// 107.3).
    pub fn only_costs_with_x() -> ManaRestriction {
        ManaRestriction {
            costs_with_x: true,
            ..ManaRestriction::default()
        }
    }

    /// "Spend this mana only to activate power-up abilities" (rules 106.6,
    /// 702.193a).
    pub fn only_power_up_abilities() -> ManaRestriction {
        ManaRestriction {
            power_up_abilities: true,
            ..ManaRestriction::default()
        }
    }

    /// "Spend this mana only to pay cumulative upkeep costs" (rules 106.6,
    /// 702.24a).
    pub fn only_cumulative_upkeep() -> ManaRestriction {
        ManaRestriction {
            cumulative_upkeep: true,
            ..ManaRestriction::default()
        }
    }

    /// "This mana can't be spent to cast a nonartifact spell" / "...
    /// nonartifact spells" (rule 106.6): artifact spells, the abilities of
    /// any source, and any other cost (special actions, costs paid while
    /// resolving) remain allowed.
    pub fn cant_cast_nonartifact_spells() -> ManaRestriction {
        ManaRestriction {
            spells: Some(ObjectFilter::spell().with_type(crate::card::CardType::Artifact)),
            abilities_of: Some(ObjectFilter::in_zone(crate::target::FilterZone::Any)),
            other_costs: true,
            ..ManaRestriction::default()
        }
    }
}

/// Rule 116.2: the special actions a mana restriction may name (rule
/// 106.6).
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum SpecialActionKind {
    /// Rule 116.2m: paying a locked door's unlock cost (709.5e).
    UnlockDoor,
    /// Rule 116.2b: turning a face-down permanent face up (708.7).
    TurnFaceUp,
    /// Rules 116.2h / 702.143a: foretelling a card from your hand (paying
    /// its {2}).
    Foretell,
    /// Rules 116.2g / 702.139a: putting your companion into your hand
    /// (paying {3}).
    Companion,
    /// Rules 116.2b / 702.37e: turning a face-down permanent face up by
    /// paying its morph cost ("pay a morph cost"; a megamorph cost is a
    /// morph cost, 702.37b). `TurnFaceUp` covers it.
    MorphCost,
    /// Rules 116.2b / 701.40b: turning a manifested creature face up by
    /// paying its mana cost ("pay a mana cost to turn a manifested creature
    /// face up"). `TurnFaceUp` covers it.
    ManifestedManaCost,
}

impl SpecialActionKind {
    /// Whether mana spendable on this special action may pay for `paid`
    /// (rule 106.6): the same kind, or turning a permanent face up
    /// (`TurnFaceUp`) for either narrower way of doing it.
    pub fn covers(self, paid: SpecialActionKind) -> bool {
        self == paid
            || (self == SpecialActionKind::TurnFaceUp
                && matches!(
                    paid,
                    SpecialActionKind::MorphCost | SpecialActionKind::ManifestedManaCost
                ))
    }
}

/// Rule 106.6: an additional effect that applies to the spell the mana is
/// spent on (checked against the spell as it's cast).
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum ManaRider {
    /// "When that mana is spent to cast [spells], copy that spell and you may
    /// choose new targets for the copy" (a delayed triggered ability,
    /// 106.6 / 603.7a).
    CopySpell { spells: ObjectFilter },
    /// "When you spend this mana to cast [spells] [or activate an ability],
    /// [effect]" (rules 106.6, 603.7a: a delayed triggered ability of the
    /// source of the mana): `effect` with the spell as
    /// `Objects::Triggering`; `on_ability`, with the ability on the stack
    /// as `Objects::Triggering`, when it's spent to activate one that isn't
    /// a mana ability. With `this_turn`, "when you spend this mana ... this
    /// turn" (rule 514.2): not once the turn has ended, for mana kept
    /// longer.
    WhenSpent {
        spells: ObjectFilter,
        effect: Box<crate::effect::Effect>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on_ability: Option<Box<crate::effect::Effect>>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        this_turn: bool,
    },
    /// "If that mana is spent on [spells], it gains [keyword] until end of
    /// turn" (an effect on the spell that carries over to the permanent it
    /// becomes, rule 400.7a); with `lasts`, "it gains [keyword]" with no
    /// duration (611.2a: until the game ends).
    SpellGainsKeyword {
        spells: ObjectFilter,
        keyword: crate::ability::Keyword,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        lasts: bool,
    },
    /// "[If that mana is spent on / Spend this mana only to cast]
    /// [spells], and that spell can't be countered" (rules 106.6, 101.2):
    /// the spell it's spent on, if it matches, gains "this spell can't be
    /// countered" (spent on any of its costs, an additional cost included).
    SpellCantBeCountered { spells: ObjectFilter },
    /// "If that mana is spent on [spells], it gains [ability]" (rules 106.6,
    /// 400.7a: an effect on the spell that carries over to the permanent it
    /// becomes, until end of turn): riot ("it gains riot", 702.136, asked
    /// as it enters), "that creature enters with an additional +1/+1
    /// counter on it" (`StaticAbility::EntersWithCounters` on itself,
    /// 614.1c). A keyword alone is `SpellGainsKeyword`.
    SpellGainsAbility {
        spells: ObjectFilter,
        ability: Box<crate::ability::Ability>,
    },
}

/// One mana in a pool (rule 106.4), with anything its producer attached to
/// it (rule 106.6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ManaUnit {
    pub kind: ManaType,
    pub restriction: Option<ManaRestriction>,
    pub rider: Option<ManaRider>,
    /// "Until end of turn, you don't lose this mana as steps and phases end."
    pub persistent: bool,
    /// The permanent whose ability produced it (for riders that trigger).
    pub source: Option<crate::ids::ObjectId>,
    /// With `persistent`: it's kept only "until end of combat" (firebending,
    /// rule 702.189a), not until end of turn.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub until_end_of_combat: bool,
    /// Rules 106.3 / 107.4h: produced by a snow source (judged as the mana
    /// was produced), so it can pay {S}.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub snow: bool,
}

impl ManaUnit {
    pub fn plain(kind: ManaType) -> Self {
        ManaUnit {
            kind,
            restriction: None,
            rider: None,
            persistent: false,
            source: None,
            until_end_of_combat: false,
            snow: false,
        }
    }
}

/// What one mana may pay for, a bit each: what it may be spent as, by
/// `ManaType::index`, and the constants below.
pub type MaySpend = u16;

/// Rule 107.4h: {S}, for mana from a snow source.
const FOR_SNOW: MaySpend = 1 << 6;
/// Generic mana.
const FOR_GENERIC: MaySpend = 1 << 7;
/// The costs of the mana abilities activated for the rest.
const FOR_SOURCES: MaySpend = 1 << 8;

/// A mana cost a pool couldn't pay: what tells the search for a payment
/// which mana could.
#[derive(Clone, Debug)]
pub struct UnpaidMana {
    /// Rule 107.4e: the ways to pay it, one for each choice of its hybrid
    /// symbols' halves: for each mana of the cost, what can pay it.
    ways: Vec<Vec<MaySpend>>,
    /// Rule 609.4b: the types it may be spent as, for each type of mana and
    /// whether it's from a snow source.
    as_though: Vec<((ManaType, bool), [bool; 6])>,
    /// Rule 106.6: whether each of the mana `with_unpaid` was asked about
    /// may be spent on it.
    pub usable: Vec<bool>,
}

impl UnpaidMana {
    pub(crate) fn new(
        cost: &ManaCost,
        x: u32,
        as_though: Vec<((ManaType, bool), [bool; 6])>,
        usable: Vec<bool>,
    ) -> Self {
        let bit = |kind: ManaType| 1 << kind.index();
        // As `ManaPool::pay_fixed` has them.
        let way = |cost: ManaCost| {
            let mut needs: Vec<MaySpend> = vec![];
            for symbol in &cost.symbols {
                if let ManaSymbol::OfX(mana) = symbol {
                    let colors = mana.colors().into_iter().map(ManaType::from_color);
                    let own = match mana.one_of_each {
                        true => 0,
                        false => colors.map(bit).sum(),
                    };
                    needs.push(own | if mana.or_any { FOR_GENERIC } else { 0 });
                }
            }
            let generic = cost.generic() - needs.len() as u32 + x * cost.x_count();
            for color in Color::ALL {
                let mana = bit(ManaType::from_color(color));
                needs.extend(vec![mana; cost.colored_requirement(color) as usize]);
            }
            let colorless = cost.colorless_requirement() as usize;
            needs.extend(vec![bit(ManaType::Colorless); colorless]);
            needs.extend(vec![FOR_SNOW; cost.snow_requirement() as usize]);
            needs.extend(vec![FOR_GENERIC; generic as usize]);
            needs
        };
        UnpaidMana {
            ways: cost.hybrid_choices().into_iter().map(way).collect(),
            as_though,
            usable,
        }
    }

    /// Everything it asks for: mana that differs in nothing else pays for it
    /// alike.
    pub fn asks(&self) -> MaySpend {
        self.ways.iter().flatten().fold(0, |all, need| all | need)
    }

    /// The fewest mana that would pay it, whatever their types.
    pub fn fewest(&self) -> usize {
        self.numbers().min().unwrap_or(0)
    }

    /// Whether it takes that many whichever pay it (rule 107.4e: a
    /// monocolored hybrid symbol takes one or two).
    pub fn takes_a_fixed_number(&self) -> bool {
        self.numbers().all(|n| n == self.fewest())
    }

    /// The most mana any way to pay it takes.
    pub fn most(&self) -> usize {
        self.numbers().max().unwrap_or(0)
    }

    /// How many mana each way to pay it takes.
    fn numbers(&self) -> impl Iterator<Item = usize> {
        self.ways.iter().map(Vec::len)
    }

    /// Whether every mana may be spent only as what it is: then what
    /// [`Self::could_be_paid_with`] says is all there is to it, but for
    /// restrictions on the mana itself (rule 106.6).
    pub fn spends_as_is(&self) -> bool {
        self.as_though
            .iter()
            .all(|((kind, _), types)| (0..6).all(|i| types[i] == (i == kind.index())))
    }

    /// What a mana of this type may be spent as.
    pub fn may_spend(&self, kind: ManaType, snow: bool) -> MaySpend {
        let types = self.as_though.iter().find(|(m, _)| *m == (kind, snow));
        let types = types.map_or([true; 6], |(_, types)| *types);
        let bits = (0..6).filter(|i| types[*i]).map(|i| 1 << i);
        let snow = if snow { FOR_SNOW } else { 0 };
        bits.sum::<MaySpend>() | snow | FOR_GENERIC | FOR_SOURCES
    }

    /// What a mana of this type pays for, with no effect that lets it be
    /// spent as another.
    pub(crate) fn only_as(kind: ManaType) -> MaySpend {
        1 << kind.index() | FOR_GENERIC
    }

    /// What pays for generic mana alone (a card exiled for delve, 702.66a).
    pub(crate) const GENERIC: MaySpend = FOR_GENERIC;

    /// Mana that may pay for anything.
    pub(crate) const ANY: MaySpend = MaySpend::MAX;

    /// Rule 106.6: mana that can't be spent on this cost: only, as far as is
    /// looked at here, on what another source takes.
    pub(crate) const UNUSABLE: MaySpend = FOR_SOURCES;

    /// Whether all of `mana` with at most `more` of `others` could pay it
    /// and `first` more mana, whatever its type, for the sources' own costs.
    /// What's left over stays in the pool.
    pub fn could_be_paid_with(
        &self,
        mana: &[MaySpend],
        others: &[MaySpend],
        more: usize,
        first: usize,
    ) -> bool {
        self.ways.iter().any(|way| {
            let needs = way.len() + first;
            if needs > mana.len() + more.min(others.len()) {
                return false;
            }
            let units: Vec<MaySpend> = mana.iter().chain(others).copied().collect();
            let pays = |unit: usize, need: usize| {
                let need = way.get(need).copied().unwrap_or(FOR_SOURCES);
                units[unit] & need != 0
            };
            // Each mana of the cost takes a unit that can pay it, those
            // taken so far rearranged when none is left (augmenting paths):
            // first of `mana` alone. A unit once taken stays taken, so what
            // `mana` can't pay takes that many of the others and no more.
            let mut payer_of: Vec<Option<usize>> = vec![None; units.len()];
            let mut take = |need: usize, among: usize| {
                let mut seen = vec![false; among];
                takes_unit(need, &pays, &mut seen, &mut payer_of)
            };
            let unpaid: Vec<usize> = (0..needs).filter(|n| !take(*n, mana.len())).collect();
            unpaid.len() <= more && unpaid.iter().all(|n| take(*n, units.len()))
        })
    }
}

/// Whether `need` finds a unit among the first `seen.len()` that pays it, the
/// needs those pay for so far moved to others as it takes (an augmenting
/// path, for `UnpaidMana::could_be_paid_with`).
fn takes_unit(
    need: usize,
    pays: &dyn Fn(usize, usize) -> bool,
    seen: &mut [bool],
    payer_of: &mut [Option<usize>],
) -> bool {
    for unit in 0..seen.len() {
        if seen[unit] || !pays(unit, need) {
            continue;
        }
        seen[unit] = true;
        if payer_of[unit].is_none_or(|other| takes_unit(other, pays, seen, payer_of)) {
            payer_of[unit] = Some(need);
            return true;
        }
    }
    false
}

/// The mana a player keeps for what they still need: each of `needs` is one
/// mana, by which of the units could be it. As many as can be have a unit of
/// their own.
pub(crate) struct KeptMana<'a> {
    needs: &'a [Vec<bool>],
    /// What each unit is kept for.
    kept_for: Vec<Option<usize>>,
    spent: Vec<bool>,
}

impl<'a> KeptMana<'a> {
    pub(crate) fn new(needs: &'a [Vec<bool>], units: usize) -> KeptMana<'a> {
        let mut kept = KeptMana {
            needs,
            kept_for: vec![None; units],
            spent: vec![false; units],
        };
        for need in 0..needs.len() {
            kept.keep(need);
        }
        kept
    }

    /// Keeps a unit left for `need`, those kept for others moved if that
    /// takes it; whether one could be.
    fn keep(&mut self, need: usize) -> bool {
        let pays = |unit: usize, need: usize| self.needs[need][unit];
        takes_unit(need, &pays, &mut self.spent.clone(), &mut self.kept_for)
    }

    /// How many of the needs have a unit of their own.
    pub(crate) fn met(&self) -> usize {
        self.kept_for.iter().flatten().count()
    }

    /// Whether spending `unit` leaves something without mana that would have
    /// had it.
    fn needs(&self, unit: usize) -> bool {
        self.needed(&[unit]) > 0
    }

    /// How many of the needs spending these units leaves without mana that
    /// would have had it.
    pub(crate) fn needed(&self, units: &[usize]) -> usize {
        if units.iter().all(|unit| self.kept_for[*unit].is_none()) {
            return 0;
        }
        let mut after = KeptMana {
            needs: self.needs,
            kept_for: self.kept_for.clone(),
            spent: self.spent.clone(),
        };
        after.spend_all(units)
    }

    fn spend(&mut self, unit: usize) {
        if !self.spent[unit] {
            self.spend_all(&[unit]);
        }
    }

    /// Spends these units, others kept in their place where they can be;
    /// for how many needs none can.
    pub(crate) fn spend_all(&mut self, units: &[usize]) -> usize {
        let mut without = vec![];
        for unit in units {
            self.spent[*unit] = true;
            without.extend(self.kept_for[*unit].take());
        }
        without.retain(|need| !self.keep(*need));
        without.len()
    }
}

/// The mana that paid a cost (rule 601.2h).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManaPaid {
    pub units: Vec<ManaUnit>,
    /// The mana among it spent on an X whose payment is restricted
    /// (`ManaSymbol::OfX`): as much as can be of the first color allowed,
    /// in WUBRG order.
    pub on_x: Vec<ManaType>,
}

/// A player's mana pool (rule 106.4): the mana in it, in the order it was
/// added. Each unit remembers its restrictions (106.6).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ManaPool {
    pub units: Vec<ManaUnit>,
}

impl ManaPool {
    pub fn add(&mut self, kind: ManaType, n: u32) {
        for _ in 0..n {
            self.units.push(ManaUnit::plain(kind));
        }
    }

    pub fn add_unit(&mut self, unit: ManaUnit) {
        self.units.push(unit);
    }

    pub fn get(&self, kind: ManaType) -> u32 {
        self.units.iter().filter(|u| u.kind == kind).count() as u32
    }

    pub fn total(&self) -> u32 {
        self.units.len() as u32
    }

    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }

    /// Rule 500.4: the pool empties as a step or phase ends, except for
    /// mana an effect says isn't lost this way.
    pub fn clear(&mut self) {
        self.units.retain(|u| u.persistent);
    }

    /// Pays `cost` (with `x` as the value of each X) using every unit.
    pub fn pay(&mut self, cost: &ManaCost, x: u32) -> Result<Vec<ManaUnit>, ManaShortfall> {
        let all = vec![true; self.units.len()];
        self.pay_with(cost, x, &all, &[])
    }

    /// Whether mana of the types `mana`, of which `snow` came from snow
    /// sources, could pay `cost` using at most `most` of it: with mana, so a
    /// Phyrexian symbol (107.4f) takes a mana of its color, and with X 0
    /// (107.3g).
    pub fn could_pay(cost: &ManaCost, mana: &[ManaType], snow: &[ManaType], most: u32) -> bool {
        let mut snow = snow.to_vec();
        let units = mana
            .iter()
            .map(|kind| {
                let from_snow = snow.iter().position(|k| k == kind);
                ManaUnit {
                    snow: from_snow.map(|i| snow.remove(i)).is_some(),
                    ..ManaUnit::plain(*kind)
                }
            })
            .collect();
        let symbols = cost
            .symbols
            .iter()
            .map(|symbol| match symbol {
                ManaSymbol::Phyrexian(c) => ManaSymbol::Colored(*c),
                ManaSymbol::HybridPhyrexian(a, b) => ManaSymbol::Hybrid(*a, *b),
                other => *other,
            })
            .collect();
        let cost = ManaCost {
            symbols,
            then: cost.then.clone(),
        };
        let mut pool = ManaPool { units };
        pool.pay(&cost, 0)
            .is_ok_and(|spent| spent.len() <= most as usize)
    }

    /// Pays `cost` from the pool using only the units marked `usable`
    /// (rule 106.6 restrictions are checked by the caller, which knows what
    /// the mana is being spent on). `as_though` is, for each unit, the types
    /// (by `ManaType::index`) it may be spent as (rule 609.4b), its own
    /// included unless an effect says otherwise; a unit past its end is spent
    /// as its own type. Returns the units
    /// spent; on failure the pool is unchanged.
    ///
    /// Rule 118.3: colored and colorless requirements are paid first, then
    /// the generic part; restricted units are spent before unrestricted
    /// ones and colorless before colored (WUBRG order) so that flexible
    /// mana stays in the pool. Hybrid symbols (107.4e) try each choice.
    pub fn pay_with(
        &mut self,
        cost: &ManaCost,
        x: u32,
        usable: &[bool],
        as_though: &[[bool; 6]],
    ) -> Result<Vec<ManaUnit>, ManaShortfall> {
        self.pay_keeping(cost, x, usable, as_though, &[])
            .map(|spent| spent.units)
    }

    /// Like `pay_with`, but of the mana that could pay each part, what the
    /// player needs for something else is spent last. Each of `keep` is one
    /// mana they still need: which of the units could be it. Which mana pays
    /// is the player's to decide (rules 106.4, 601.2h); keeping what else
    /// they need lets a later cost be paid from what's left.
    pub fn pay_keeping(
        &mut self,
        cost: &ManaCost,
        x: u32,
        usable: &[bool],
        as_though: &[[bool; 6]],
        keep: &[Vec<bool>],
    ) -> Result<ManaPaid, ManaShortfall> {
        let kept = KeptMana::new(keep, self.units.len());
        let mut last = None;
        // Rule 107.4e: of the ways to pay hybrid symbols, the first that
        // spends the least of what's kept.
        let mut best: Option<(usize, Vec<(usize, bool)>)> = None;
        for fixed in cost.hybrid_choices() {
            match self.pay_fixed(&fixed, x, usable, as_though, keep) {
                Ok(spent) => {
                    let units: Vec<usize> = spent.iter().map(|(i, _)| *i).collect();
                    let takes = kept.needed(&units);
                    if best.as_ref().is_none_or(|(least, _)| takes < *least) {
                        best = Some((takes, spent));
                    }
                    if takes == 0 {
                        break;
                    }
                }
                Err(e) => last = Some(e),
            }
        }
        if let Some((_, spent)) = best {
            return Ok(self.take(&spent));
        }
        let short = last.expect("at least one way to pay");
        Err(self.shortfall(cost, x, usable, as_though, short))
    }

    /// Why no way to pay `cost` works, `last` being the last way's
    /// shortfall. Rule 107.4e: with hybrid symbols that one names a half
    /// the player needn't choose, so it's what the rest of the cost lacks,
    /// or else the hybrid symbols.
    fn shortfall(
        &self,
        cost: &ManaCost,
        x: u32,
        usable: &[bool],
        as_though: &[[bool; 6]],
        last: ManaShortfall,
    ) -> ManaShortfall {
        let (hybrid, rest): (Vec<_>, Vec<_>) = cost.symbols.iter().partition(|s| {
            matches!(
                s,
                ManaSymbol::Hybrid(..) | ManaSymbol::MonoHybrid(_) | ManaSymbol::ColorlessHybrid(_)
            )
        });
        if hybrid.is_empty() {
            return last;
        }
        let rest = ManaCost::from(rest);
        let mut short = None;
        for fixed in rest.hybrid_choices() {
            match self.pay_fixed(&fixed, x, usable, as_though, &[]) {
                Ok(_) => return ManaShortfall::Hybrid(hybrid),
                Err(e) => short = Some(e),
            }
        }
        short.unwrap_or(last)
    }

    /// The fewest mana that pay `cost` with this X, whatever their types:
    /// rule 107.4e: a monocolored hybrid symbol takes one or two.
    pub(crate) fn fewest_to_pay(cost: &ManaCost, x: u32) -> u32 {
        cost.hybrid_choices()
            .iter()
            .map(|c| c.mana_value() + x * c.x_count())
            .min()
            .unwrap_or(0)
    }

    /// Whether `cost` takes as many mana whichever pay it.
    pub(crate) fn takes_a_fixed_number(cost: &ManaCost) -> bool {
        let choices = cost.hybrid_choices();
        choices
            .iter()
            .all(|c| c.mana_value() == choices[0].mana_value())
    }

    /// Removes the units at these indices, each with whether it pays for X.
    fn take(&mut self, spent: &[(usize, bool)]) -> ManaPaid {
        let mut paid = ManaPaid::default();
        for (i, unit) in std::mem::take(&mut self.units).into_iter().enumerate() {
            match spent.iter().find(|(at, _)| *at == i) {
                Some((_, on_x)) => {
                    if *on_x {
                        paid.on_x.push(unit.kind);
                    }
                    paid.units.push(unit);
                }
                None => self.units.push(unit),
            }
        }
        paid
    }

    /// Pays `cost` with exactly the units at `chosen` (indices into
    /// `units`): the player's own choice of which mana in the pool pays
    /// what (rules 106.4, 601.2g-h). The chosen units must all be `usable`,
    /// distinct, and together pay the whole cost with nothing left over;
    /// otherwise the pool is unchanged and the shortfall (or surplus) is
    /// reported.
    pub fn pay_chosen(
        &mut self,
        cost: &ManaCost,
        x: u32,
        usable: &[bool],
        as_though: &[[bool; 6]],
        chosen: &[usize],
    ) -> Result<ManaPaid, ManaChoiceError> {
        let mut seen = vec![false; self.units.len()];
        for &i in chosen {
            if i >= self.units.len() || seen[i] {
                return Err(ManaChoiceError::NoSuchUnit(i));
            }
            if !usable.get(i).copied().unwrap_or(true) {
                return Err(ManaChoiceError::Unusable(i));
            }
            seen[i] = true;
        }
        // Rule 107.4e: a monocolored hybrid symbol is paid with one mana or
        // two, so the amount needed depends on how each is paid.
        let needed_for = |c: &ManaCost| (c.mana_value() + x * c.x_count()) as usize;
        let choices: Vec<ManaCost> = cost
            .hybrid_choices()
            .into_iter()
            .filter(|c| needed_for(c) == chosen.len())
            .collect();
        if choices.is_empty() {
            return Err(ManaChoiceError::WrongAmount {
                chosen: chosen.len() as u32,
                needed: needed_for(cost) as u32,
            });
        }
        // Only the chosen units are candidates; since they are exactly as
        // many as the cost needs, a successful payment spends all of them.
        let mut last = None;
        for fixed in choices {
            match self.pay_fixed(&fixed, x, &seen, as_though, &[]) {
                Ok(spent) => return Ok(self.take(&spent)),
                Err(e) => last = Some(e),
            }
        }
        let short = last.expect("at least one way to pay");
        Err(ManaChoiceError::Shortfall(
            self.shortfall(cost, x, &seen, as_though, short),
        ))
    }

    /// Chooses which units pay a cost without hybrid symbols; returns their
    /// indices, each with whether it pays for a restricted X.
    ///
    /// Each mana of the cost takes the best unit left that can pay it. A
    /// unit that may be spent as several types (609.4b) can take what a
    /// later mana needs, so one that finds nothing left has the units
    /// taken so far rearranged (Kuhn's augmenting paths): the cost is paid
    /// whenever it can be.
    fn pay_fixed(
        &self,
        cost: &ManaCost,
        x: u32,
        usable: &[bool],
        as_though: &[[bool; 6]],
        keep: &[Vec<bool>],
    ) -> Result<Vec<(usize, bool)>, ManaShortfall> {
        /// One mana of the cost.
        #[derive(Clone, Copy)]
        enum Need {
            OfX(XMana),
            Type(ManaType),
            Snow,
            Generic,
        }
        // Rule 609.4b: whether unit `i` may be spent as mana of `kind`.
        let spends_as = |i: usize, kind: ManaType| match as_though.get(i) {
            Some(types) => types[kind.index()],
            None => self.units[i].kind == kind,
        };
        // Rule 106.6: some mana can't pay generic costs.
        let pays_generic = |i: usize| {
            !self.units[i]
                .restriction
                .as_ref()
                .is_some_and(|r| r.not_generic)
        };
        let of_its_colors = |i: usize, mana: XMana| {
            let mut colors = mana.colors().into_iter();
            colors.any(|c| spends_as(i, ManaType::from_color(c)))
        };
        let pays = |i: usize, need: Need| {
            usable.get(i).copied().unwrap_or(true)
                && match need {
                    // An X beyond one mana of each color can't be paid.
                    Need::OfX(mana) => {
                        !mana.one_of_each
                            && pays_generic(i)
                            && (mana.or_any || of_its_colors(i, mana))
                    }
                    Need::Type(kind) => spends_as(i, kind),
                    // Rule 107.4h: one mana from a snow source, of any type.
                    Need::Snow => self.units[i].snow,
                    Need::Generic => pays_generic(i),
                }
        };
        // The specific mana, the X first: mana of its own colors goes to it
        // before mana spent as though it were.
        let mut needs: Vec<(Need, ManaShortfall)> = vec![];
        let of_x: Vec<XMana> = cost
            .symbols
            .iter()
            .filter_map(|s| match s {
                ManaSymbol::OfX(mana) => Some(*mana),
                _ => None,
            })
            .collect();
        for (k, mana) in of_x.iter().enumerate() {
            let needed = (of_x.len() - k) as u32;
            needs.push((Need::OfX(*mana), ManaShortfall::X(needed)));
        }
        for color in Color::ALL {
            let kind = ManaType::from_color(color);
            for needed in (1..=cost.colored_requirement(color)).rev() {
                needs.push((Need::Type(kind), ManaShortfall::Type { kind, needed }));
            }
        }
        let kind = ManaType::Colorless;
        for needed in (1..=cost.colorless_requirement()).rev() {
            needs.push((Need::Type(kind), ManaShortfall::Type { kind, needed }));
        }
        for needed in (1..=cost.snow_requirement()).rev() {
            needs.push((Need::Snow, ManaShortfall::Snow(needed)));
        }
        let generic = cost.generic() - of_x.len() as u32 + x * cost.x_count();
        for needed in (1..=generic).rev() {
            needs.push((Need::Generic, ManaShortfall::Generic(needed)));
        }

        // Which mana of the cost each unit pays.
        let mut owner: Vec<Option<usize>> = vec![None; self.units.len()];
        // What each unit left is kept for.
        let mut kept = KeptMana::new(keep, self.units.len());
        for at in 0..needs.len() {
            let need = needs[at].0;
            let pick = (0..self.units.len())
                .filter(|i| owner[*i].is_none() && pays(*i, need))
                .min_by_key(|i| {
                    let u = &self.units[*i];
                    // Restricted mana first, and snow mana last, so it's
                    // left for {S}.
                    let flexible = (u.restriction.is_none(), u.rider.is_none(), u.snow);
                    // What the need itself prefers, before and after that.
                    let (first, then) = match need {
                        // Mana of the colors allowed, in WUBRG order.
                        Need::OfX(mana) => {
                            let own = u.kind.color().is_some_and(|c| mana.colors().contains(&c));
                            ((!own, u.kind.index()), false)
                        }
                        // Mana of that type before mana spent as though.
                        Need::Type(kind) => ((false, 0), u.kind != kind),
                        Need::Snow => ((false, 0), false),
                        // Colorless first.
                        Need::Generic => ((false, 0), u.kind != ManaType::Colorless),
                    };
                    let needed = kept.needs(*i);
                    (first, needed, flexible, then, u.kind.index())
                });
            match pick {
                Some(i) => owner[i] = Some(at),
                None => {
                    // `at` takes a unit whose mana of the cost another unit
                    // can pay instead.
                    fn rearrange(
                        at: usize,
                        pays: &dyn Fn(usize, usize) -> bool,
                        seen: &mut [bool],
                        owner: &mut [Option<usize>],
                    ) -> bool {
                        for i in 0..owner.len() {
                            if seen[i] || !pays(i, at) {
                                continue;
                            }
                            seen[i] = true;
                            if owner[i].is_none_or(|other| rearrange(other, pays, seen, owner)) {
                                owner[i] = Some(at);
                                return true;
                            }
                        }
                        false
                    }
                    let mut seen = vec![false; self.units.len()];
                    let can = |i: usize, n: usize| pays(i, needs[n].0);
                    if !rearrange(at, &can, &mut seen, &mut owner) {
                        return Err(needs[at].1.clone());
                    }
                }
            }
            for (i, _) in owner.iter().enumerate().filter(|(_, o)| o.is_some()) {
                kept.spend(i);
            }
        }
        Ok(owner
            .into_iter()
            .enumerate()
            .filter_map(|(i, o)| {
                // Other mana paid for the generic mana left instead.
                let on_x = |need| matches!(need, Need::OfX(mana) if of_its_colors(i, mana));
                o.map(|at| (i, on_x(needs[at].0)))
            })
            .collect())
    }
}

impl fmt::Display for ManaPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return write!(f, "(empty)");
        }
        for kind in ManaType::ALL {
            for _ in 0..self.get(kind) {
                write!(f, "{{{}}}", kind.symbol())?;
            }
        }
        Ok(())
    }
}
