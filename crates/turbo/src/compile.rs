//! Compiles card definitions into the tables, refusing what they say that
//! this engine can't do exactly.
use crate::cards::*;
use crate::state::{Step, TARGETS};
use mtg_engine_core::subtypes;
use mtg_engine_core::{CardDefinition, Keyword};
use serde_json::Value;

type Res<T> = Result<T, String>;

/// An enum as serde writes it: the variant and what it holds.
fn variant(v: &Value) -> Res<(&str, &Value)> {
    match v {
        Value::String(s) => Ok((s, &Value::Null)),
        Value::Object(m) if m.len() == 1 => {
            let (k, v) = m.iter().next().unwrap();
            Ok((k, v))
        }
        _ => Err(format!("not a variant: {v}")),
    }
}

/// `v`'s fields must be these or say nothing.
fn only(v: &Value, fields: &[&str]) -> Res<()> {
    let m = v.as_object().ok_or_else(|| format!("no fields: {v}"))?;
    for (k, v) in m {
        let nothing = match v {
            // Mana added to a cost, or life to a payment.
            Value::Number(n) if k == "extra_generic" || k == "life" => n.as_i64() == Some(0),
            // How many modes, of none.
            Value::Number(n) if k == "choose" => n.as_i64() == Some(0),
            // Only damage that isn't combat damage.
            Value::Bool(false) if k == "combat" => false,
            Value::Null | Value::Bool(false) => true,
            Value::Array(a) => a.is_empty(),
            _ => false,
        };
        if !nothing && k != "text" && !fields.contains(&k.as_str()) {
            return Err(format!("{k}: {v}"));
        }
    }
    Ok(())
}

fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

fn index(v: &Value) -> Res<u8> {
    v.as_u64()
        .map(|n| n as u8)
        .ok_or_else(|| format!("a number: {v}"))
}

/// Whether this word is anywhere in it.
fn mentions(v: &Value, word: &str) -> bool {
    match v {
        Value::String(s) => s == word,
        Value::Array(a) => a.iter().any(|x| mentions(x, word)),
        Value::Object(o) => o.iter().any(|(k, x)| k == word || mentions(x, word)),
        _ => false,
    }
}

/// Whether it asks if this card is in a graveyard.
fn in_graveyard(v: &Value) -> bool {
    match v {
        Value::Array(all) => all.iter().any(in_graveyard),
        Value::Object(o) => {
            let it = &v["Matches"];
            it["what"] == "This" && it["filter"]["zone"] == "Graveyard"
                || o.values().any(in_graveyard)
        }
        _ => false,
    }
}

/// Speaks of what is `called` so as of what it's about.
fn about_it(v: &mut Value, called: &str) -> Res<()> {
    if let Some(name) = v.get("Called") {
        if name != called {
            return Err("what was named before".into());
        }
        *v = "Triggering".into();
        return Ok(());
    }
    match v {
        Value::Array(a) => a.iter_mut().try_for_each(|x| about_it(x, called)),
        Value::Object(o) => o.values_mut().try_for_each(|x| about_it(x, called)),
        _ => Ok(()),
    }
}

/// Speaks of each opponent, the one there is, where it speaks of the player
/// it goes through them for.
fn of_opponent(v: &mut Value) {
    match v {
        Value::Array(a) => a.iter_mut().for_each(of_opponent),
        Value::Object(o) => o.iter_mut().for_each(|(k, x)| match x.as_str() {
            Some("ThatPlayer") if k == "Controller" || k == "Owner" => *x = "Opponent".into(),
            Some("ThatPlayer") => *x = "EachOpponent".into(),
            _ => of_opponent(x),
        }),
        _ => {}
    }
}

/// Rule 305.6: what lands of this type tap for.
fn mana_of(subtype: &str) -> Option<&'static str> {
    Some(match subtype {
        "Plains" => "White",
        "Island" => "Blue",
        "Swamp" => "Black",
        "Mountain" => "Red",
        "Forest" => "Green",
        _ => return None,
    })
}

fn color(name: &str) -> Res<u8> {
    ["White", "Blue", "Black", "Red", "Green", "Colorless"]
        .iter()
        .position(|c| *c == name)
        .map(|i| i as u8)
        .ok_or_else(|| format!("color {name}"))
}

fn colors(v: &Value) -> Res<u8> {
    let mut mask = 0;
    for c in list(v) {
        mask |= 1 << color(c.as_str().unwrap_or(""))?;
    }
    Ok(mask)
}

fn types(v: &Value) -> Res<u8> {
    let mut mask = 0;
    for t in list(v) {
        mask |= match t.as_str().unwrap_or("") {
            "Creature" => ty::CREATURE,
            "Land" => ty::LAND,
            "Instant" => ty::INSTANT,
            "Sorcery" => ty::SORCERY,
            "Artifact" => ty::ARTIFACT,
            "Enchantment" => ty::ENCHANTMENT,
            "Planeswalker" => ty::PLANESWALKER,
            // Nothing here is a battle.
            "Battle" => 0,
            other => return Err(format!("type {other}")),
        };
    }
    Ok(mask)
}

fn supers(v: &Value) -> Res<u8> {
    let mut mask = 0;
    for t in list(v) {
        mask |= match t.as_str().unwrap_or("") {
            "Basic" => sup::BASIC,
            "Legendary" => sup::LEGENDARY,
            other => return Err(format!("supertype {other}")),
        };
    }
    Ok(mask)
}

fn who(v: &Value) -> Res<Who> {
    Ok(match variant(v)? {
        ("Any", _) => Who::Any,
        ("You", _) => Who::You,
        ("Opponent", _) => Who::Opponent,
        ("TargetPlayer", n) => Who::Target(index(n)?),
        ("ThatPlayer", _) => Who::That,
        ("TriggeringPlayer", _) => Who::Triggering,
        ("DealtCombatDamageBySource", _) => Who::DealtDamage,
        (other, _) => return Err(format!("player {other}")),
    })
}

fn cost(v: &Value) -> Res<Cost> {
    cost_or_life(v, false)
}

/// The same with mana for each Phyrexian symbol, if there may be some.
fn cost_or_life(v: &Value, life: bool) -> Res<Cost> {
    let mut c = Cost::default();
    only(v, &["symbols"])?;
    for s in list(&v["symbols"]) {
        match variant(s)? {
            ("Generic", n) => c.generic += index(n)?,
            ("Colored", k) => {
                let k = color(k.as_str().unwrap_or(""))?;
                c.pips[k as usize] += 1;
                c.mask |= 1 << k;
            }
            ("Hybrid", two) => {
                let two = colors(two)?;
                if c.hybrid.1 > 0 && c.hybrid.0 != two {
                    return Err("two kinds of hybrid mana".into());
                }
                c.hybrid = (two, c.hybrid.1 + 1);
            }
            ("MonoHybrid", k) => {
                let k = 1 << color(k.as_str().unwrap_or(""))?;
                if c.mono & k == 0 {
                    c.mono |= k;
                } else if c.mono == k {
                    c.monos += 1;
                } else {
                    return Err("mana symbols MonoHybrid, some twice".into());
                }
            }
            ("X", _) => c.x += 1,
            // `Compiler::phyrexian` sees to the life.
            ("Phyrexian", k) if life => {
                let k = color(k.as_str().unwrap_or(""))?;
                c.pips[k as usize] += 1;
                c.mask |= 1 << k;
            }
            (other, _) => return Err(format!("mana symbol {other}")),
        }
    }
    c.total = c.generic + c.pips.iter().sum::<u8>() + c.hybrid.1 + 2 * c.twos();
    Ok(c)
}

fn player(v: &Value) -> Res<Sel> {
    Ok(match variant(v)? {
        ("Controller", _) => Sel::You,
        ("EachOpponent", _) => Sel::EachOpponent,
        ("EachPlayer", _) => Sel::EachPlayer,
        ("Target", n) => Sel::Target(index(n)?),
        ("ControllerOfTarget", n) => Sel::ControllerOf(index(n)?),
        ("ThatPlayer", _) => Sel::That,
        ("Triggering", _) => Sel::TriggeringPlayer,
        ("ControllerOf", x) if x == "Triggering" => Sel::ControllerOfTriggering,
        ("OwnerOfTarget", n) => Sel::OwnerOf(index(n)?),
        ("EachWhoDoes", _) => Sel::WhoDoes,
        ("EachTargetPlayer", _) => Sel::EachTarget,
        (other, _) => return Err(format!("player {other}")),
    })
}

fn one(v: &Value) -> Res<One> {
    Ok(match variant(v)? {
        ("This", _) => One::This,
        ("Target", n) => One::Target(index(n)?),
        ("Triggering", _) => One::Triggering,
        ("Affected", _) => One::Affected,
        ("PaidForCost", _) => One::Paid,
        ("Called", _) => One::Named,
        (other, _) => return Err(format!("one object: {other}")),
    })
}

fn step(v: &Value) -> Res<Step> {
    match v.as_str() {
        Some("Upkeep") => Ok(Step::Upkeep),
        Some("Draw") => Ok(Step::Draw),
        Some("PrecombatMain") => Ok(Step::PrecombatMain),
        Some("BeginningOfCombat") => Ok(Step::BeginningOfCombat),
        Some("PostcombatMain") => Ok(Step::PostcombatMain),
        Some("End") => Ok(Step::End),
        _ => Err(format!("step {v}")),
    }
}

/// What an event is about.
#[derive(Default)]
struct Event {
    object: Option<F>,
    player: Option<Who>,
    step: Option<Step>,
    from: Option<String>,
    to: Option<String>,
    source: Option<F>,
    combat: Option<bool>,
    nth: Option<u8>,
    at_least: Option<u8>,
    counter: Option<Counter>,
    before: bool,
    loyalty: bool,
}

/// What is asked of the events of a turn.
#[derive(Copy, Clone, PartialEq)]
enum Tally {
    /// Whether there was one.
    Any,
    Count,
    Sum,
}

/// Whether some amount in it is X.
/// What was picked for a cost is kept for one of them.
fn one_pick(p: &Price) -> Res<()> {
    let picks = [
        p.sacrifice.is_some(),
        p.exile.is_some(),
        p.discard > 0,
        p.tap_others.is_some(),
        p.crew > 0,
        p.remove_from.is_some(),
    ];
    match picks.iter().filter(|x| **x).count() {
        0 | 1 => Ok(()),
        _ => Err("costs of two kinds to pick".into()),
    }
}

fn says_x(v: &Value) -> bool {
    match v {
        Value::Array(all) => all.iter().any(says_x),
        Value::Object(all) => all.values().any(says_x),
        v => v == "X",
    }
}

fn intern<T: PartialEq + Copy>(list: &mut Vec<T>, x: T) -> u16 {
    match list.iter().position(|y| *y == x) {
        Some(i) => i as u16,
        None => {
            list.push(x);
            list.len() as u16 - 1
        }
    }
}

/// Of two players, who isn't one is the other.
fn whose(who: Who, not: bool) -> Res<Who> {
    match (who, not) {
        (_, false) => Ok(who),
        (Who::You, _) => Ok(Who::Opponent),
        (Who::Opponent, _) => Ok(Who::You),
        _ => Err("filter: not some player's".into()),
    }
}

fn skip(n: usize) -> u16 {
    n as u16
}

impl Table {
    /// Compiles `def`; an error names what it says that this engine can't do.
    pub fn add(&mut self, def: &CardDefinition) -> Res<u16> {
        self.add_json(&serde_json::to_value(def).map_err(|e| e.to_string())?)
    }

    fn subtypes(&mut self, v: &Value) -> Res<u128> {
        let mut mask = 0;
        for t in list(v) {
            let t = t.as_str().ok_or("subtype")?;
            let i = match self.subtype_names.iter().position(|x| x == t) {
                Some(i) => i,
                None => {
                    use mtg_engine_core::CardType as T;
                    let i = self.subtype_names.len();
                    if i >= 128 {
                        return Err("more than 128 subtypes".into());
                    }
                    self.subtype_names.push(t.to_string());
                    if mana_of(t).is_some() {
                        self.basic_types |= 1 << i;
                    }
                    if t == "Equipment" {
                        self.equipment |= 1 << i;
                    }
                    for (bit, k) in [
                        T::Creature,
                        T::Land,
                        T::Instant,
                        T::Sorcery,
                        T::Artifact,
                        T::Enchantment,
                        T::Planeswalker,
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if subtypes::corresponds_to(t, &[k]) {
                            self.subtypes_of[bit] |= 1 << i;
                        }
                    }
                    i
                }
            };
            mask |= 1u128 << i;
        }
        Ok(mask)
    }

    fn name(&mut self, name: &str) -> u16 {
        let next = self.names.len() as u16;
        *self.names.entry(name.to_string()).or_insert(next)
    }

    fn counter(&mut self, v: &Value) -> Res<Counter> {
        Ok(match variant(v)? {
            ("PlusOnePlusOne", _) => Counter::P1,
            ("MinusOneMinusOne", _) => Counter::Own(MINUS),
            ("Loyalty", _) => Counter::Loyalty,
            ("Named", n) => match n.as_str().ok_or("counter")? {
                "stun" => Counter::Stun,
                // Rules 122.1a-c: these do something by themselves.
                name if ["shield", "exalted"].contains(&name)
                    || name.starts_with(['+', '-'])
                    || Keyword::from_counter_name(name).is_some() =>
                {
                    return Err(format!("{name} counters"));
                }
                name => {
                    let i = self.counters.iter().position(|c| c == name);
                    let i = i.unwrap_or_else(|| {
                        self.counters.push(name.to_string());
                        self.counters.len() - 1
                    }) as u8;
                    if name == "hone" {
                        self.hone = Some(i);
                    }
                    Counter::Own(i)
                }
            },
            (other, _) => return Err(format!("counter {other}")),
        })
    }

    pub(crate) fn filter(&mut self, v: &Value) -> Res<F> {
        only(v, &["zone", "all"])?;
        let mut f = SAME;
        f.zone = match v["zone"].as_str() {
            Some("Any") => In::Any,
            Some("Battlefield") => In::Battlefield,
            Some("Stack") => In::Stack,
            Some("Graveyard") => In::Graveyard,
            Some("Hand") => In::Hand,
            Some("Library") => In::Library,
            Some("Exile") => In::Exile,
            _ => return Err(format!("zone {}", v["zone"])),
        };
        for q in list(&v["all"]) {
            let (not, q) = match variant(q)? {
                ("Not", q) => (true, q),
                _ => (false, q),
            };
            let (what, x) = variant(q)?;
            let flag = match what {
                "Source" => match x.as_str().unwrap_or("") {
                    "Itself" => is::ITSELF,
                    "EnchantedOrEquipped" => is::HOST,
                    "ChosenType" => is::CHOSEN_TYPE,
                    "ChosenColor" => is::CHOSEN_COLOR,
                    "ChosenName" => is::CHOSEN_NAME,
                    "Granter" => is::GRANTER,
                    "TargetsIt" => is::TARGETS_IT,
                    "DamagedByIt" => is::DAMAGED_BY_IT,
                    "ExiledWithIt" => is::HELD,
                    other => return Err(format!("filter: source {other}")),
                },
                "Tapped" => is::TAPPED,
                "Attacking" => is::ATTACKING,
                "InCombat" => is::IN_COMBAT,
                "Token" => is::TOKEN,
                "WithSingleTarget" => is::SINGLE_TARGET,
                "EnteredZoneThisTurn" => is::NEW_HERE,
                "TopOfLibrary" => is::TOP,
                "CastFromHand" => is::FROM_HAND,
                "Prepared" => is::PREPARED,
                "DealtCombatDamage" => is::DEALT_COMBAT_DAMAGE,
                "ToughnessAbovePower" => is::TOUGHER,
                "AttackedThisTurn" => is::ATTACKED,
                "XInManaCost" => is::HAS_X,
                "AnyCounter" => is::ANY_COUNTER,
                "Multicolored" => is::MULTICOLORED,
                "Is" => match variant(x)? {
                    ("Called", n) if *n == *self.called => is::NAMED,
                    ("Affected", _) => is::AFFECTED,
                    ("Triggering", _) => is::TRIGGERING,
                    (other, _) => return Err(format!("filter: is {other}")),
                },
                "Counter" => match self.counter(x)? {
                    Counter::P1 => is::P1_COUNTER,
                    Counter::Own(k) if !not => {
                        f.own = Some(k);
                        continue;
                    }
                    c => return Err(format!("filter: counter {c:?}")),
                },
                "IsTarget" if x == 0 => is::TARGET,
                "SameNameAsTarget" if x == 0 => is::NAMED_AS_TARGET,
                _ => 0,
            };
            if flag != 0 {
                if not {
                    f.isnt |= flag;
                } else {
                    f.is |= flag;
                }
                continue;
            }
            let bounds = |r: &Value| -> Res<(i32, i32)> {
                only(r, &["min", "max"])?;
                Ok((
                    r["min"].as_i64().map_or(i32::MIN, |n| n as i32),
                    r["max"].as_i64().map_or(i32::MAX, |n| n as i32),
                ))
            };
            match (what, not) {
                ("Type", false) if f.types == 0 => f.types = types(x)?,
                ("Type", true) => f.not_types |= types(x)?,
                ("Supertype", false) => f.supers |= supers(x)?,
                ("Supertype", true) => f.not_supers |= supers(x)?,
                ("Color", _) if list(x).next().is_none() => {
                    return Err("colours chosen some other way".into());
                }
                ("Color", false) if f.colors == 0 => f.colors = colors(x)?,
                ("Color", true) => f.not_colors |= colors(x)?,
                ("Controller", not) if f.controller == Who::Any => {
                    f.controller = whose(who(x)?, not)?;
                }
                ("Owner", not) if f.owner == Who::Any => f.owner = whose(who(x)?, not)?,
                ("Keyword", _) => {
                    let k = keyword(x.as_str().unwrap_or("")).ok_or("keyword filter")?;
                    if not { f.not_kw |= k } else { f.kw |= k }
                }
                ("Subtype", false) if f.subtypes == 0 => f.subtypes = self.subtypes(x)?,
                ("Subtype", true) => f.not_subtypes |= self.subtypes(x)?,
                ("Power", false) => f.power = bounds(x)?,
                ("Toughness", false) => f.toughness = bounds(x)?,
                ("ManaValue", false) => f.mana_value = bounds(x)?,
                ("ManaValueAmount", false) => {
                    only(x, &["min", "max"])?;
                    let min = (!x["min"].is_null()).then(|| self.num(&x["min"]));
                    let max = (!x["max"].is_null()).then(|| self.num(&x["max"]));
                    f.mana_value_of = (min.transpose()?, max.transpose()?);
                }
                ("Name", false) => f.name = Some(self.name(x.as_str().ok_or("name")?)),
                // "That aren't creatures of the chosen type", of creatures.
                ("AnyOf", true) if x[1].is_null() => {
                    let g = self.filter(&x[0])?;
                    let g = self.filters[g as usize];
                    let one = Filter {
                        zone: f.zone,
                        types: f.types,
                        is: g.is,
                        ..SAME
                    };
                    if g != one || !g.is.is_power_of_two() {
                        return Err("filter AnyOf, not".into());
                    }
                    f.isnt |= g.is;
                }
                ("Targeting", false) if f.targets.is_none() => f.targets = Some(self.filter(x)?),
                ("TargetingPlayer", false) if f.targets_player.is_none() => {
                    f.targets_player = Some(who(x)?)
                }
                ("AttackingPlayer", false) if f.attacks.is_none() => {
                    only(x, &["player", "or_planeswalker"])?;
                    let who = match variant(&x["player"])? {
                        ("TriggeringPlayer", _) => Who::Triggering,
                        _ => who(&x["player"])?,
                    };
                    f.attacks = Some((who, x["or_planeswalker"] == true));
                }
                ("AnyOf", false) if f.any_of.1 == 0 => {
                    let all: Vec<F> = list(x).map(|x| self.filter(x)).collect::<Res<_>>()?;
                    let of: Vec<Filter> = all.iter().map(|i| self.filters[*i as usize]).collect();
                    f.any_of = (self.filters.len() as u16, of.len() as u8);
                    self.filters.extend(of);
                }
                _ => return Err(format!("filter {what}{}", if not { ", not" } else { "" })),
            }
        }
        // Elsewhere it's its owner who controls it.
        let apart = matches!(f.zone, In::Any | In::Stack | In::Battlefield);
        if !apart && f.controller == Who::Any {
            f.controller = std::mem::replace(&mut f.owner, Who::Any);
        }
        Ok(intern(&mut self.filters, f))
    }

    fn itself(&self, f: F) -> bool {
        let f = &self.filters[f as usize];
        *f == Filter {
            is: is::ITSELF,
            zone: f.zone,
            ..SAME
        }
    }

    fn sel(&mut self, v: &Value) -> Res<Sel> {
        Ok(match variant(v)? {
            ("Target", n) => Sel::Target(index(n)?),
            ("EachTarget", _) => Sel::EachTarget,
            ("This", _) => Sel::This,
            ("Triggering", _) => Sel::Triggering,
            ("Matching" | "Each", f) => Sel::Each(self.filter(f)?),
            ("Called", n) if *n == *self.called => Sel::Named,
            ("Attached", _) => Sel::Host,
            ("ExiledWithThis", _) => Sel::Held,
            ("PaidForCost", _) => Sel::Paid,
            ("Players", p) => player(p)?,
            (other, _) => return Err(format!("objects {other}")),
        })
    }

    fn num(&mut self, v: &Value) -> Res<Num> {
        let (name, x) = variant(v)?;
        Ok(match name {
            "Fixed" => Num::Fixed(x.as_i64().ok_or("amount")? as i32),
            "X" => Num::X,
            "EventAmount" => Num::Event,
            "Listings" => Num::Listings,
            "Called" if *x == *self.called => Num::Named,
            // It adds up over the text.
            "ExcessNamed" if *x == *self.damage_called && self.damages == 1 => Num::Excess,
            "ThisAbilityResolutionsThisTurn" => {
                self.counting = true;
                Num::Resolutions
            }
            "LifeOf" => Num::Life(player(x)?),
            "Aggregate" => {
                only(x, &["over", "what"])?;
                let ("Matching", f) = variant(&x["over"])? else {
                    return Err(format!("amount over {}", x["over"]));
                };
                let f = self.filter(f)?;
                if let Ok(("TotalCounters", c)) = variant(&x["what"]) {
                    return Ok(Num::TotalCounters(f, self.counter(c)?));
                }
                if x["what"] == serde_json::json!({"DistinctSubtypes": "Planeswalker"}) {
                    return Ok(Num::PlaneswalkerTypes(f));
                }
                match x["what"].as_str().unwrap_or("") {
                    "DistinctColors" => Num::DistinctColors(f),
                    "Count" => Num::Count(f),
                    "TotalPower" => Num::TotalPower(f),
                    "TotalToughness" => Num::TotalToughness(f),
                    "GreatestPower" => Num::GreatestPower(f),
                    "GreatestToughness" => Num::GreatestToughness(f),
                    "GreatestManaValue" => Num::GreatestManaValue(f),
                    "DistinctPowers" => Num::DistinctPowers(f),
                    "BasicLandTypes" => Num::BasicLandTypes(f),
                    "DistinctCardTypes" => Num::CardTypes(f),
                    "DistinctNames" => Num::DistinctNames(f),
                    "DistinctManaValues" => Num::DistinctManaValues(f),
                    other => return Err(format!("aggregate {other}")),
                }
            }
            "Quantity" => {
                only(x, &["of", "what"])?;
                let of = one(&x["of"])?;
                match variant(&x["what"])? {
                    ("Power", _) => Num::Power(of),
                    ("Toughness", _) => Num::Toughness(of),
                    ("ManaValue", _) => Num::ManaValue(of),
                    ("CardManaValue", _) => Num::CardManaValue(of),
                    ("ManaSpentToCast", _) => {
                        self.asks_paid = true;
                        Num::Spent(of)
                    }
                    ("ColorsOfManaSpentToCast", _) => {
                        self.asks_paid = true;
                        Num::Hues(of)
                    }
                    ("ValueOfX", _) => Num::XOf(of),
                    ("ColorCount", _) => Num::Colors(of),
                    ("Counters", c) => Num::Counters(of, self.counter(c)?),
                    (other, _) => return Err(format!("quantity {other}")),
                }
            }
            "Minus" if *x == serde_json::json!([{"LifeOf": "Controller"}, "StartingLife"]) => {
                Num::LifeOverStart
            }
            "Minus" => {
                let (a, b) = (self.num(&x[0])?, self.num(&x[1])?);
                Num::Minus(intern(&mut self.nums, a), intern(&mut self.nums, b))
            }
            "TwoToThePowerOf" => {
                let n = self.num(x)?;
                Num::Power2(intern(&mut self.nums, n))
            }
            "Half" => {
                only(x, &["of", "round_up"])?;
                let mut n = self.num(&x["of"])?;
                if x["round_up"] == true {
                    n = Num::Plus(intern(&mut self.nums, n), 1);
                }
                Num::Over(intern(&mut self.nums, n), 2)
            }
            "CountEvents"
                if *x
                    == serde_json::json!({
                        "event": {"kind": "SpellCast", "when": [{"CastBefore": "Triggering"}]},
                        "window": "ThisTurn"}) =>
            {
                Num::CastBefore(One::Triggering)
            }
            "Scaled" => {
                let n = self.num(&x[0])?;
                Num::Times(
                    intern(&mut self.nums, n),
                    x[1].as_i64().ok_or("scaled")? as i32,
                )
            }
            "Plus" => {
                let k = match variant(&x[1]) {
                    Ok(("Fixed", k)) => k.as_i64(),
                    _ => x[1].as_i64(),
                };
                let n = self.num(&x[0])?;
                Num::Plus(intern(&mut self.nums, n), k.ok_or("plus")? as i32)
            }
            "IfElse" => {
                only(x, &["condition", "then", "otherwise"])?;
                let (c, a, b) = (
                    self.cond(&x["condition"])?,
                    self.num(&x["then"])?,
                    self.num(&x["otherwise"])?,
                );
                Num::IfElse(
                    intern(&mut self.conds, c),
                    intern(&mut self.nums, a),
                    intern(&mut self.nums, b),
                )
            }
            "DividedBy" => {
                only(x, &["of", "divisor"])?;
                let n = self.num(&x["of"])?;
                let k = index(&x["divisor"])?.max(1) as i32;
                Num::Over(intern(&mut self.nums, n), k)
            }
            "SumEvents" => self.log(x, Tally::Sum)?,
            "CountEvents" => self.log(x, Tally::Count)?,
            other => return Err(format!("amount {other}")),
        })
    }

    fn event(&mut self, v: &Value) -> Res<(String, Event)> {
        only(v, &["kind", "when"])?;
        let mut e = Event::default();
        for w in list(&v["when"]) {
            match variant(w)? {
                ("Object", f) => e.object = Some(self.filter(f)?),
                ("Player", p) => e.player = Some(who(p)?),
                ("Step", s) => e.step = Some(step(s)?),
                ("From", z) => e.from = z.as_str().map(Into::into),
                ("To", z) => e.to = z.as_str().map(Into::into),
                ("Source", f) => e.source = Some(self.filter(f)?),
                ("Combat", b) => e.combat = b.as_bool(),
                ("Nth", n) => e.nth = Some(index(n)?),
                ("AmountAtLeast", n) => e.at_least = Some(index(n)?),
                ("Counter", c) => e.counter = Some(self.counter(c)?),
                ("CastBefore", t) if t == "Triggering" => e.before = true,
                ("LoyaltyAbility", _) => e.loyalty = true,
                // Whose zone it was put into, of one that isn't on the
                // battlefield.
                ("PlayerIs", p) => {
                    e.player = Some(match variant(p)? {
                        ("Target", n) => Who::Target(index(n)?),
                        ("Controller", _) => Who::You,
                        (other, _) => return Err(format!("player is {other}")),
                    })
                }
                (other, _) => return Err(format!("when {other}")),
            }
        }
        Ok((v["kind"].as_str().unwrap_or("").into(), e))
    }

    /// What happened this turn, or the last.
    fn log(&mut self, v: &Value, tally: Tally) -> Res<Num> {
        only(v, &["event", "window"])?;
        if v["window"] == "ThisResolution"
            && v["event"]
                == serde_json::json!({"kind": "ZoneChange", "when": [{"From": "Battlefield"}, {"To": "Exile"}]})
        {
            return Ok(Num::Exiled);
        }
        let last = match v["window"].as_str() {
            Some("ThisTurn") => false,
            Some("LastTurn") => true,
            _ => return Err(format!("window {}", v["window"])),
        };
        let (kind, mut e) = self.event(&v["event"])?;
        let said = [
            e.object.is_some(),
            e.from.is_some() || e.to.is_some(),
            e.combat.is_some(),
            e.loyalty,
        ];
        let others = e.step.is_some()
            || e.source.is_some()
            || e.nth.is_some()
            || e.at_least.is_some()
            || e.counter.is_some()
            || e.before;
        // That it says these of the four, and nothing else.
        let says =
            |object, zones, combat, loyalty| said == [object, zones, combat, loyalty] && !others;
        let plain = says(false, false, false, false);
        let moved = (e.from.as_deref(), e.to.as_deref());
        let (what, amounts) = match kind.as_str() {
            "Attacked" if plain => (Log::Attacked, false),
            "LifeGained" if plain => (Log::LifeGained, true),
            "LifeLost" if plain => (Log::LifeLost, true),
            "Scried" if plain => (Log::Scried, false),
            "Surveilled" if plain => (Log::Surveilled, false),
            "Drew" if plain => (Log::Drew, false),
            "Discarded" if plain => (Log::Discarded, false),
            "AbilityActivated" if says(false, false, false, true) => (Log::Loyalty, false),
            "DamageDealt" if says(false, false, true, false) && e.combat == Some(false) => {
                (Log::Burned, true)
            }
            "SpellCast" if says(true, false, false, false) => {
                match self.kind_of_spell(e.object.unwrap(), e.player) {
                    // Only whether there was one.
                    Some(Log::CastColored(_)) if tally != Tally::Any => {
                        return Err("this turn: how many spells of a color".into());
                    }
                    Some(what) => (what, false),
                    None => return Err("this turn: some spells".into()),
                }
            }
            "ZoneChange"
                if says(true, true, false, false)
                    && e.player.is_none()
                    && let Some((what, by)) =
                        self.kind_of_move(moved, self.filters[e.object.unwrap() as usize]) =>
            {
                e.player = Some(by);
                (what, false)
            }
            "ZoneChange"
                if says(false, true, false, false)
                    && moved == (Some("Library"), Some("Graveyard")) =>
            {
                (Log::Milled, false)
            }
            "ZoneChange"
                if says(true, true, false, false)
                    && moved == (Some("Battlefield"), Some("Graveyard"))
                    && e.player.is_none()
                    && !last
                    && self.filters[e.object.unwrap() as usize]
                        == (Filter {
                            types: ty::CREATURE,
                            ..SAME
                        }) =>
            {
                return Ok(Num::ThisTurn(Log::Died, Who::Any));
            }
            _ => return Err(format!("this turn: {kind}")),
        };
        // How often it happened isn't how much in all.
        if amounts && tally == Tally::Count || !amounts && tally == Tally::Sum {
            return Err(format!("this turn, how much: {kind}"));
        }
        let Some(p) = e.player else {
            return Err(format!("this turn: {kind}, whoever did"));
        };
        Ok(if last {
            Num::LastTurn(what, p)
        } else {
            Num::ThisTurn(what, p)
        })
    }

    /// Which moves of cards from one zone to another the turn keeps count of,
    /// and whose they are.
    fn kind_of_move(&self, moved: (Option<&str>, Option<&str>), f: Filter) -> Option<(Log, Who)> {
        let card = Filter {
            zone: In::Any,
            ..SAME
        };
        let creature = Filter {
            types: ty::CREATURE,
            ..SAME
        };
        let owned = |by| f == Filter { owner: by, ..card };
        let theirs = |by| {
            f == Filter {
                controller: by,
                ..creature
            }
        };
        let either = [Who::You, Who::Opponent].into_iter();
        match moved {
            (Some("Graveyard"), None) => either
                .map(|by| (Log::LeftGraveyard, by))
                .find(|x| owned(x.1)),
            (Some("Battlefield"), Some("Graveyard")) => {
                either.map(|by| (Log::Lost, by)).find(|x| theirs(x.1))
            }
            (None, Some("Exile")) => {
                let card = Filter {
                    isnt: is::TOKEN,
                    ..card
                };
                (f == card).then_some((Log::Exiled, Who::Any))
            }
            _ => None,
        }
    }

    /// Of which spells the turn keeps count, if it's these, cast by the
    /// player.
    fn kind_of_spell(&self, f: F, by: Option<Who>) -> Option<Log> {
        let mut f = self.filters[f as usize];
        if Some(f.controller) == by {
            f.controller = Who::Any;
        }
        let all = Filter {
            zone: In::Stack,
            ..SAME
        };
        if f == all {
            Some(Log::Cast)
        } else if f
            == (Filter {
                not_types: ty::CREATURE,
                ..all
            })
        {
            Some(Log::CastNoncreature)
        } else if f
            == (Filter {
                types: ty::INSTANT | ty::SORCERY,
                ..all
            })
        {
            Some(Log::CastSpells)
        } else if f.colors != 0
            && f == (Filter {
                colors: f.colors,
                ..all
            })
        {
            Some(Log::CastColored(f.colors))
        } else {
            None
        }
    }

    fn cond(&mut self, v: &Value) -> Res<Cond> {
        let (name, x) = variant(v)?;
        Ok(match name {
            "AmountAtLeast" | "AmountEquals" => {
                only(x, &["amount", "n"])?;
                let n = x["n"].as_i64().ok_or("at least")? as i32;
                let a = self.num(&x["amount"])?;
                if name == "AmountEquals" {
                    Cond::Equals(a, n)
                } else {
                    Cond::AtLeast(a, n)
                }
            }
            "Happened"
                if x["window"] == "ThisTurn"
                    && x["event"]
                        == serde_json::json!({"kind": "CountersPut", "when": [
                            {"Object": {"zone": "Battlefield", "all": [{"Source": "Itself"}]}},
                            {"Player": "You"}]}) =>
            {
                Cond::Grew
            }
            "Happened"
                if x["window"] == "ThisResolution"
                    && x["event"]
                        == serde_json::json!({"kind": "Drew", "when": [{"Player": "You"}]}) =>
            {
                Cond::DrewNow
            }
            // One of one.
            "ForAnyPlayer" if x["players"] == "EachOpponent" => {
                only(x, &["players", "condition"])?;
                let mut c = x["condition"].clone();
                of_opponent(&mut c);
                self.cond(&c)?
            }
            "Happened" => Cond::AtLeast(self.log(x, Tally::Any)?, 1),
            "YourTurn" => Cond::YourTurn,
            "DuringCombat" => {
                only(x, &[])?;
                Cond::InCombat
            }
            "Kicked" => Cond::Kicked,
            "YouCastIt" | "WasCast" => Cond::YouCastIt,
            "CastFromHand" => Cond::CastFromHand,
            "CastFromGraveyard" => Cond::CastFromGraveyard,
            "All" | "Any" => {
                let mut out = None;
                for c in list(x) {
                    let c = self.cond(c)?;
                    out = Some(match out {
                        None => c,
                        Some(before) => {
                            let two = [before, c].map(|c| intern(&mut self.conds, c));
                            if name == "All" {
                                Cond::Both(two[0], two[1])
                            } else {
                                Cond::Either(two[0], two[1])
                            }
                        }
                    });
                }
                out.ok_or("a condition of none")?
            }
            "YouSacrificedThisWay" => Cond::Sacrificed,
            "Matches"
                if x["what"]["Called"] == *self.called
                    && x["filter"]
                        == serde_json::json!({"zone": "Library", "all": ["TopOfLibrary"]}) =>
            {
                Cond::OnTop
            }
            "Matches" => {
                only(x, &["what", "filter"])?;
                Cond::Matches(one(&x["what"])?, self.filter(&x["filter"])?)
            }
            "Not" => {
                let c = self.cond(x)?;
                Cond::Not(intern(&mut self.conds, c))
            }
            other => return Err(format!("condition {other}")),
        })
    }

    fn condition(&mut self, v: &Value) -> Res<Option<Cond>> {
        if v.is_null() {
            Ok(None)
        } else {
            self.cond(v).map(Some)
        }
    }

    fn specs(&mut self, v: &Value) -> Res<Box<[Spec]>> {
        let mut out: Vec<Spec> = vec![];
        for (i, t) in list(v).enumerate() {
            only(
                t,
                &[
                    "filter",
                    "optional",
                    "separate_word",
                    "any_number",
                    "divide_total",
                    "max_count",
                    "different_controller_from",
                    "same_zone_as",
                    "attached_to_target",
                    "kicked",
                    "distinct_controllers",
                    "one_per_card_type",
                ],
            )?;
            for of in [
                "different_controller_from",
                "same_zone_as",
                "attached_to_target",
            ] {
                if !t[of].is_null() && (t[of] != 0 || i == 0) {
                    return Err(format!("{of} another target"));
                }
            }
            let what = match variant(&t["filter"])? {
                ("AnyTarget", _) => Target::Any,
                ("PlayerOrPlaneswalker", _) => Target::PlayerOrPlaneswalker,
                ("Player", p) => Target::Player(who(p)?),
                ("Object", f) => Target::Object(self.filter(f)?),
                ("AnyOf", v)
                    if *v
                        == serde_json::json!([
                            {"Object": {"zone": "Stack", "all": ["WithSingleTarget"]}},
                            {"StackAbility": {"controller": "Any", "single_target": true, "triggered_only": false}}
                        ]) =>
                {
                    Target::OneTarget
                }
                ("AnyOf", v)
                    if v[1]
                        == serde_json::json!({"StackAbility": {"controller": "Any", "triggered_only": false}})
                        && v[2].is_null()
                        && v[0]["Object"]["zone"] == "Stack" =>
                {
                    Target::SpellOrAbility(self.filter(&v[0]["Object"])?)
                }
                ("StackAbility", x) if x["controller"] == "Any" => {
                    only(x, &["controller"])?;
                    Target::Ability
                }
                (other, x) => return Err(format!("target {other} {x}")),
            };
            let total = |v: &Value| match v.is_null() {
                true => Ok(0),
                false => match variant(v)? {
                    ("Fixed", n) => index(n),
                    _ => Err(format!("divided {v}")),
                },
            };
            let divided = total(&t["divide_total"])?;
            if divided as usize > crate::state::TARGETS {
                return Err("divided among too many targets".into());
            }
            let up_to_x = t["max_count"] == "X";
            // Each gets one or more, so there can't be more of them.
            if !up_to_x && !t["max_count"].is_null() && total(&t["max_count"])? != divided {
                return Err("max_count".into());
            }
            // One for each opponent is one.
            let single = t["distinct_controllers"] == true;
            if single {
                let one = match what {
                    Target::Object(f) => self.filters[f as usize].controller == Who::Opponent,
                    _ => false,
                };
                if !one {
                    return Err("targets with different controllers".into());
                }
            }
            out.push(Spec {
                what,
                optional: t["optional"] == true,
                same_word: i > 0 && t["separate_word"] != true,
                other_controller: !t["different_controller_from"].is_null(),
                same_zone: !t["same_zone_as"].is_null(),
                attached: !t["attached_to_target"].is_null(),
                kicked: t["kicked"].as_bool(),
                any_number: t["any_number"] == true && !single,
                up_to_x,
                divided,
                per_type: t["one_per_card_type"] == true,
            });
        }
        let last = out.len().saturating_sub(1);
        if out.iter().take(last).any(|s| s.any_number || s.divided > 0) {
            return Err("any number of targets, then others".into());
        }
        Ok(out.into())
    }

    /// Several abilities as a card that has them; their keywords apart.
    fn holder(&mut self, abilities: &[&Value]) -> Res<(u32, u16)> {
        let mut kw = 0;
        let mut others = vec![];
        for a in abilities {
            match variant(a)? {
                ("Keyword", k) => {
                    kw |= keyword(k.as_str().unwrap_or("")).ok_or_else(|| format!("keyword {k}"))?
                }
                _ => others.push((*a).clone()),
            }
        }
        if others.is_empty() {
            return Ok((kw, 0));
        }
        let mut c = Card::default();
        self.abilities(&mut c, &others)?;
        if !c.statics.is_empty()
            || !c.mods.is_empty()
            || c.rules != 0
            || c.unblockable_by.is_some()
            || c.hexproof_from != (0, 0)
        {
            return Err("gives a static ability".into());
        }
        self.cards.push(c);
        Ok((kw, self.cards.len() as u16 - 1))
    }

    fn change(&mut self, v: &Value) -> Res<u16> {
        only(
            v,
            &[
                "add_types",
                "set_types",
                "add_subtypes",
                "set_subtypes",
                "all_creature_types",
                "add_chosen_type",
                "set_colors",
                "set_name",
                "lose_all_abilities",
                "add_abilities",
                "set_base_pt",
            ],
        )?;
        let (kw, holder) = self.holder(&list(&v["add_abilities"]).collect::<Vec<_>>())?;
        let given = |k: &str| !v[k].is_null();
        // Rule 305.7: it would lose its abilities, and make that mana.
        let lands = self.subtypes(&v["add_subtypes"])? | self.subtypes(&v["set_subtypes"])?;
        if lands & self.basic_types != 0 {
            return Err("is made a basic land type".into());
        }
        if list(&v["set_subtypes"]).any(|x| x == "Aura") {
            return Err("is made an Aura".into());
        }
        let c = Change {
            add_types: types(&v["add_types"])?,
            set_types: given("set_types")
                .then(|| types(&v["set_types"]))
                .transpose()?,
            add_subtypes: self.subtypes(&v["add_subtypes"])?,
            set_subtypes: given("set_subtypes")
                .then(|| self.subtypes(&v["set_subtypes"]))
                .transpose()?,
            all_creature_types: v["all_creature_types"] == true,
            chosen_type: v["add_chosen_type"] == true,
            set_colors: given("set_colors")
                .then(|| colors(&v["set_colors"]))
                .transpose()?,
            set_name: v["set_name"].as_str().map(|n| self.name(n)),
            lose_abilities: v["lose_all_abilities"] == true,
            kw,
            holder,
            size: given("set_base_pt").then(|| {
                let n = |i: usize| v["set_base_pt"][i].as_i64().unwrap_or(0) as i32;
                (n(0), n(1))
            }),
            plus: (0, 0),
        };
        self.losers += c.lose_abilities as usize;
        Ok(intern(&mut self.changes, c))
    }

    fn grant(&mut self, ability: &Value) -> Res<u16> {
        let (kw, holder) = self.holder(&[ability])?;
        let c = Change {
            kw,
            holder,
            ..Change::default()
        };
        Ok(intern(&mut self.changes, c))
    }

    fn block(&mut self, v: &Value) -> Res<Vec<Op>> {
        let mut ops = vec![];
        if !v.is_null() {
            self.effect(v, &mut ops, &mut None)?;
        }
        Ok(ops)
    }

    /// The instructions of `v`, added to `ops`. `entering` is what the next
    /// thing put onto the battlefield enters as.
    fn effect(&mut self, v: &Value, ops: &mut Vec<Op>, entering: &mut Option<u16>) -> Res<()> {
        let (name, e) = variant(v)?;
        let op = match name {
            "Sequence" => {
                for e in list(e) {
                    self.effect(e, ops, entering)?;
                }
                return Ok(());
            }
            "StartNaming" => Op::Name,
            "Name" => {
                self.called = e.as_str().unwrap_or("").into();
                let from = ops.iter().rposition(|o| *o == Op::Name).unwrap_or(0);
                // Of nothing else is it kept how much was done, and to what.
                let kept = |o: &Op| {
                    matches!(
                        o,
                        Op::Name
                            | Op::If(..)
                            | Op::Skip(_)
                            | Op::May(_)
                            | Op::Damage { .. }
                            | Op::DamageEach(_)
                            | Op::Destroy(_)
                            | Op::Exile(_)
                            | Op::ExileUntil(_)
                            | Op::ExileTop(..)
                            | Op::ToHand(_)
                            | Op::PutOnTop(_)
                            | Op::Draw(..)
                            | Op::Discard(..)
                            | Op::DiscardAtRandom(..)
                            | Op::DiscardHand(_)
                            | Op::Mill(..)
                            | Op::Lose(..)
                            | Op::Counters(..)
                            | Op::Uncounter(..)
                            | Op::UncounterAny(..)
                            | Op::Tokens { .. }
                            | Op::Copies { .. }
                            | Op::Enter(..)
                            | Op::Choose { .. }
                            | Op::Search { .. }
                            | Op::RevealUntil { .. }
                            | Op::Sacrifice(..)
                            | Op::SacrificeThese(_)
                            | Op::Pick(..)
                            | Op::PickBy(..)
                            | Op::DiscardAny(_)
                            | Op::ExileUntilFound(..)
                            | Op::ExileUntilValue(..)
                            | Op::FlipCoins(..)
                            | Op::Surveil(_)
                            | Op::CopyTarget(..)
                            | Op::CastIt
                            | Op::That(_)
                    )
                };
                if let Some(o) = ops[from..].iter().find(|o| !kept(o)) {
                    return Err(format!("refers to what this did: {o:?}"));
                }
                if ops[from..].iter().any(|o| matches!(o, Op::Damage { .. })) {
                    self.damage_called.clone_from(&self.called);
                    self.damages += 1;
                }
                Op::Named
            }
            "BecomesCrewed" => return Ok(()),
            // Nobody's view of the game is kept here.
            "Reveal" if ops.last() == Some(&Op::Name) => {
                return Err("names what's revealed".into());
            }
            "Reveal" => return Ok(()),
            // "Copy target spell or ability."
            "If" if e["otherwise"]["CopyAbility"].is_object() => {
                only(e, &["condition", "then", "otherwise"])?;
                let target = &e["otherwise"]["CopyAbility"]["target"];
                let spell = serde_json::json!({"Matches": {"what": target, "filter": {"zone": "Stack", "all": []}}});
                let then = self.block(&e["then"])?;
                let copy = Op::CopyTarget(index(&target["Target"])?, false);
                if e["condition"] != spell || then != [copy] {
                    return Err("copies an ability".into());
                }
                ops.push(copy);
                return Ok(());
            }
            "If" => {
                only(e, &["condition", "then", "otherwise"])?;
                let c = self.cond(&e["condition"])?;
                let (then, otherwise) = (self.block(&e["then"])?, self.block(&e["otherwise"])?);
                ops.push(Op::If(c, skip(then.len() + !otherwise.is_empty() as usize)));
                ops.extend(then);
                if !otherwise.is_empty() {
                    ops.push(Op::Skip(skip(otherwise.len())));
                    ops.extend(otherwise);
                }
                return Ok(());
            }
            "Optional" => {
                only(e, &["effect"])?;
                let then = self.block(&e["effect"])?;
                ops.push(Op::May(skip(then.len())));
                ops.extend(then);
                return Ok(());
            }
            // The words an option is shown with.
            "Worded" => {
                only(e, &["text", "effect"])?;
                let block = self.block(&e["effect"])?;
                ops.extend(block);
                return Ok(());
            }
            "ChoiceOf" => {
                let blocks: Vec<Vec<Op>> = list(e).map(|e| self.block(e)).collect::<Res<_>>()?;
                let mut skips = [0; 4];
                if blocks.len() > skips.len() {
                    return Err(format!("a choice of {}", blocks.len()));
                }
                let mut rest: usize = blocks.iter().map(|b| b.len() + 1).sum();
                let mut from = 0;
                for (k, b) in blocks.iter().enumerate() {
                    skips[k] = from as u8;
                    from += b.len() + 1;
                }
                ops.push(Op::Branch(blocks.len() as u8, skips));
                for b in blocks {
                    rest -= b.len() + 1;
                    ops.extend(b);
                    ops.push(Op::Skip(skip(rest)));
                }
                return Ok(());
            }
            "EachPlayerMay" => {
                only(e, &["players", "effect"])?;
                ops.push(Op::EachMay(player(&e["players"])?));
                let then = self.block(&e["effect"])?;
                ops.extend(then);
                return Ok(());
            }
            "ChooseCreatureType" => {
                self.chooses_type = true;
                Op::ChooseType
            }
            "NextSpellThisTurn" => {
                let ok = serde_json::json!({"Static": {"Cant": [{"SpellCountered": {"by": "Any",
                    "what": {"zone": "Stack", "all": [{"Source": "Itself"}]}}}]}});
                if e["ability"] != ok
                    || e["spells"]["zone"] != "Stack"
                    || list(&e["spells"]["all"]).next().is_some()
                {
                    return Err("the next spell this turn".into());
                }
                Op::NextUncounterable
            }
            "RemoveUpToCounters" => {
                only(e, &["from", "max"])?;
                let Num::Fixed(n) = self.num(&e["max"])? else {
                    return Err("removes up to an amount of counters".into());
                };
                Op::UncounterAny(one(&e["from"])?, n as u8)
            }
            "PayOrElse" => {
                only(e, &["payer", "cost", "then", "otherwise"])?;
                let price = self.resolution_cost(&e["cost"])?;
                let price = intern(&mut self.prices, price);
                // Only what was sacrificed or discarded for it has a name.
                let p = &self.prices[price as usize];
                let named = p.sacrifice.is_some() || p.discard > 0;
                if named {
                    self.called = "paid".into();
                }
                let then = self.block(&e["then"])?;
                let otherwise = self.block(&e["otherwise"])?;
                ops.push(Op::Pay(
                    player(&e["payer"])?,
                    price,
                    skip(then.len() + !otherwise.is_empty() as usize),
                ));
                ops.extend(then);
                if !otherwise.is_empty() {
                    ops.push(Op::Skip(skip(otherwise.len())));
                    ops.extend(otherwise);
                }
                return Ok(());
            }
            "ForEachPlayer" => {
                only(e, &["players", "effect"])?;
                let p = player(&e["players"])?;
                if p == Sel::EachPlayer {
                    return Err("instructions for each player".into());
                }
                if p == Sel::EachTarget {
                    return Err("instructions for each target".into());
                }
                ops.push(Op::That(p));
                // "You may" is asked of that player.
                match variant(&e["effect"])? {
                    ("Sequence", s)
                        if matches!(variant(&s[0]), Ok(("Sequence", c))
                            if matches!(variant(&c[1]), Ok(("ChooseObjects", _)))) =>
                    {
                        let chosen = serde_json::json!({"ForEachPlayer": {"players": e["players"], "effect": e["effect"]}});
                        let keep = serde_json::json!({"ForEachPlayer": {"players": "EachOpponent", "effect": {"Sequence": [
                            {"Sequence": ["StartNaming", {"ChooseObjects": {"chooser": "ThatPlayer", "filter": {"zone": "Battlefield", "all": [{"Controller": "ThatPlayer"}]}, "count": {"Fixed": 1}, "per_type": true}}, {"Name": "chosen"}]},
                            {"Sacrifice": {"what": {"Matching": {"zone": "Battlefield", "all": [{"Controller": "ThatPlayer"}, {"Not": {"Is": {"Called": "chosen"}}}]}}, "player": "ThatPlayer"}}
                        ]}}});
                        if chosen != keep {
                            return Err("choosing what to keep".into());
                        }
                        Op::KeepOneOfEach
                    }
                    ("Optional", _) => {
                        let then = self.block(&e["effect"])?;
                        ops.extend(then);
                        Op::That(Sel::Nothing)
                    }
                    ("Sequence" | "Exile" | "If", _) => {
                        let then = self.block(&e["effect"])?;
                        ops.extend(then);
                        Op::That(Sel::Nothing)
                    }
                    (other, _) => return Err(format!("for each player: {other}")),
                }
            }
            "DealDamage" => {
                only(e, &["from", "to", "amount"])?;
                Op::Damage {
                    from: one(&e["from"])?,
                    to: self.sel(&e["to"])?,
                    n: self.num(&e["amount"])?,
                }
            }
            "DealDamageAtOnce" => {
                only(e, &["from", "parts"])?;
                let mut each = [0; 3];
                for (i, p) in list(&e["parts"]).enumerate() {
                    let (Sel::Target(t), Num::Fixed(n)) = (self.sel(&p[0])?, self.num(&p[1])?)
                    else {
                        return Err("damage at once".into());
                    };
                    if t as usize != i || i > 2 || e["from"] != "This" {
                        return Err("damage at once".into());
                    }
                    each[i] = n;
                }
                Op::DamageEach(each)
            }
            "Destroy" => Op::Destroy(self.sel(e)?),
            "Exile" => {
                only(e, &["what", "until_source_leaves"])?;
                match variant(&e["what"])? {
                    ("TopOfLibrary", t) => {
                        only(t, &["of", "count"])?;
                        Op::ExileTop(player(&t["of"])?, self.num(&t["count"])?)
                    }
                    _ if e["until_source_leaves"] == true => Op::ExileUntil(self.sel(&e["what"])?),
                    _ => Op::Exile(self.sel(&e["what"])?),
                }
            }
            "ReturnToHand" => Op::ToHand(self.sel(e)?),
            "PutIntoGraveyard" => Op::ToGraveyard(self.sel(e)?),
            "Counter" => {
                only(e, &["target"])?;
                Op::Counter(self.sel(&e["target"])?)
            }
            "Tap" => Op::Tap(self.sel(e)?),
            "Untap" => Op::Untap(self.sel(e)?),
            "UntapUpTo" => {
                only(e, &["filter", "max"])?;
                let f = self.filter(&e["filter"])?;
                if self.filters[f as usize]
                    != (Filter {
                        types: ty::LAND,
                        ..SAME
                    })
                {
                    return Err("untaps others than lands".into());
                }
                Op::UntapLands(index(&e["max"])?)
            }
            "DrawCards" => {
                only(e, &["player", "count"])?;
                Op::Draw(player(&e["player"])?, self.num(&e["count"])?)
            }
            "Discard" => {
                only(e, &["player", "count"])?;
                let p = player(&e["player"])?;
                if e["count"].is_null() {
                    Op::DiscardHand(p)
                } else {
                    Op::Discard(p, self.num(&e["count"])?)
                }
            }
            "DiscardAnyNumber" => {
                only(e, &["player"])?;
                Op::DiscardAny(player(&e["player"])?)
            }
            "ExileFromTopUntil" => {
                only(e, &["player", "until"])?;
                if e["player"] != "Controller" {
                    return Err("another player exiles until".into());
                }
                match variant(&e["until"])? {
                    ("TotalManaValueAtLeast", n) => Op::ExileUntilValue(self.num(n)?),
                    ("Matching", f) => Op::ExileUntilFound(self.filter(f)?),
                    (other, _) => return Err(format!("exiles until {other}")),
                }
            }
            // Nothing here changes how one does, or asks whether one did.
            "AsYouCascade" | "Investigated" => return Ok(()),
            "FlipCoins" => {
                only(e, &["count"])?;
                Op::FlipCoins(self.num(&e["count"])?)
            }
            "SkipTurns" => {
                only(e, &["player", "count"])?;
                Op::SkipTurns(player(&e["player"])?, self.num(&e["count"])?)
            }
            "SetX" => Op::SetX(self.num(e)?),
            "SetBasePowerToughness" => {
                only(e, &["what", "power", "toughness", "until_end_of_turn"])?;
                if e["until_end_of_turn"] != true {
                    return Err("sets a size for good".into());
                }
                if self.sizes == 0 {
                    self.changes.push(Change {
                        size: Some((0, 0)),
                        ..Change::default()
                    });
                    self.sizes = self.changes.len() as u16 - 1;
                }
                Op::Size(
                    self.sel(&e["what"])?,
                    self.num(&e["power"])?,
                    self.num(&e["toughness"])?,
                )
            }
            "MoveCounters" => {
                only(e, &["from", "to", "counter", "count"])?;
                if e["from"] != "This" {
                    return Err("moves another's counters".into());
                }
                let c = self.counter(&e["counter"])?;
                Op::MoveCounters(self.sel(&e["to"])?, c, self.num(&e["count"])?)
            }
            "ChooseCardName" if e == "LandCardName" => Op::ChooseLandName,
            "Mill" => {
                only(e, &["player", "count"])?;
                Op::Mill(player(&e["player"])?, self.num(&e["count"])?)
            }
            "GainLife" => {
                only(e, &["player", "amount"])?;
                Op::Gain(player(&e["player"])?, self.num(&e["amount"])?)
            }
            "LoseLife" => {
                only(e, &["player", "amount"])?;
                Op::Lose(player(&e["player"])?, self.num(&e["amount"])?)
            }
            "PlayerCounters" => {
                only(e, &["player", "counter", "count"])?;
                let Num::Fixed(n) = self.num(&e["count"])? else {
                    return Err("player counters".into());
                };
                if e["counter"] != serde_json::json!({"Named": "poison"}) {
                    return Err(format!("player counters {}", e["counter"]));
                }
                Op::Poison(player(&e["player"])?, n as u8)
            }
            "Scry" => Op::Scry(self.num(e)?),
            "Surveil" => Op::Surveil(self.num(e)?),
            "Pump" => {
                only(e, &["what", "power", "toughness"])?;
                Op::Pump(
                    self.sel(&e["what"])?,
                    self.num(&e["power"])?,
                    self.num(&e["toughness"])?,
                )
            }
            "Continuous" => {
                only(e, &["what", "kind", "until_end_of_turn"])?;
                let change = match variant(&e["kind"])? {
                    ("GainAbility", a) => self.grant(a)?,
                    ("Characteristics", c) => self.change(c)?,
                    (other, _) => return Err(format!("continuous {other}")),
                };
                let until = match e["until_end_of_turn"] == true {
                    true => End::Turn,
                    false => End::Never,
                };
                Op::Change(self.sel(&e["what"])?, change, until)
            }
            "UntilCast" => {
                only(e, &["card", "effect"])?;
                let mut inner = self.block(&e["effect"])?;
                match inner[..] {
                    [Op::Change(_, _, ref mut until @ End::Turn)] if e["card"] == "PaidForCost" => {
                        *until = End::Cast
                    }
                    _ => return Err("until something is cast".into()),
                }
                ops.extend(inner);
                return Ok(());
            }
            "BecomeCopy" => {
                only(e, &["of", "except", "until_end_of_turn"])?;
                only(&e["except"], &[])?;
                if e["until_end_of_turn"] != true {
                    return Err("becomes a copy for good".into());
                }
                Op::BecomeCopy(self.sel(&e["of"])?)
            }
            "Repeat" => {
                only(e, &["times", "effect"])?;
                if e["effect"] != "Proliferate" {
                    return Err("repeats an effect".into());
                }
                Op::Proliferate(self.num(&e["times"])?)
            }
            "Proliferate" => Op::Proliferate(Num::Fixed(1)),
            // Nobody has cards outside the game here.
            "RevealFromOutsideGame" => return Ok(()),
            "UntilYourNextTurn" => {
                let ("Pump", x) = variant(e)? else {
                    return Err("until your next turn".into());
                };
                only(x, &["what", "power", "toughness"])?;
                let (Num::Fixed(p), Num::Fixed(t)) =
                    (self.num(&x["power"])?, self.num(&x["toughness"])?)
                else {
                    return Err("until your next turn, so much".into());
                };
                let change = Change {
                    plus: (p, t),
                    ..Change::default()
                };
                let change = intern(&mut self.changes, change);
                Op::Change(self.sel(&x["what"])?, change, End::YourTurn)
            }
            "PutItsCounters" => {
                only(e, &["from", "on"])?;
                if e["from"] != "This" {
                    return Err("another's counters".into());
                }
                Op::ItsCounters(self.sel(&e["on"])?)
            }
            "DiscardAtRandom" => {
                only(e, &["player", "count"])?;
                Op::DiscardAtRandom(player(&e["player"])?, self.num(&e["count"])?)
            }
            "DamageShield" => {
                only(e, &["to", "combat", "action"])?;
                if e["combat"] != true || e["action"] != "Prevent" {
                    return Err("damage shield".into());
                }
                Op::Rules(self.sel(&e["to"])?, rule::NO_COMBAT_DAMAGE_TO)
            }
            "GrantPlayerAbilities" => {
                only(e, &["abilities", "about"])?;
                let mut rules = 0;
                for a in list(&e["abilities"]) {
                    let ("Static", s) = variant(a)? else {
                        return Err("this turn: an ability".into());
                    };
                    let about = serde_json::json!([{"Source": "WhatItsAbout"}]);
                    let yours = serde_json::json!([{"Controller": "You"}]);
                    match variant(s)? {
                        ("LegendRuleDoesntApply", x) if x["filter"]["all"] == yours => {
                            ops.push(Op::NoLegendRule);
                            return Ok(());
                        }
                        ("DamageCantBePrevented", _) => {
                            ops.push(Op::Unpreventable);
                            return Ok(());
                        }
                        ("AdditionalLand", _) => {
                            ops.push(Op::AnotherLand);
                            return Ok(());
                        }
                        ("LoyaltyAbilitiesAtInstantSpeed", x) => {
                            only(x, &["filter"])?;
                            ops.push(Op::LoyaltyAnyTime(self.filter(&x["filter"])?));
                            return Ok(());
                        }
                        ("Restriction", r) if r["filter"]["all"] == about => {
                            rules |= match r["restriction"].as_str() {
                                Some("CantBeBlocked") => rule::CANT_BE_BLOCKED,
                                Some("CantBlock") => rule::CANT_BLOCK,
                                _ => return Err(format!("this turn: {}", r["restriction"])),
                            }
                        }
                        ("Replace", r)
                            if r["event"]["PutIntoGraveyard"]["what"]["all"] == about
                                && r["instead"] == "Exile" =>
                        {
                            rules |= rule::EXILED_INSTEAD
                        }
                        ("Restriction", r)
                            if r["filter"]["all"]
                                == serde_json::json!([{"Type": ["Creature"]}, {"Controller": "You"}])
                                && r["restriction"]["MustBeBlockedByIfAble"]
                                    == serde_json::json!({"zone": "Battlefield", "all": [{"Type": ["Creature"]}]}) =>
                        {
                            ops.push(Op::MustBlockYours);
                            return Ok(());
                        }
                        (other, _) => return Err(format!("this turn: {other}")),
                    }
                }
                Op::Rules(self.sel(&e["about"])?, rules)
            }
            "ForAsLongAs"
                if *e
                    == serde_json::json!({"condition": "TheRestOfTheGame", "effect":
                        {"GrantPlayerAbilities": {"abilities": [{"Static": "NoMaximumHandSize"}]}}}) =>
            {
                Op::NoMaxHand
            }
            "PutCounters" => {
                only(e, &["on", "counter", "count"])?;
                let c = self.counter(&e["counter"])?;
                Op::Counters(self.sel(&e["on"])?, c, self.num(&e["count"])?)
            }
            "RemoveCounters" => {
                only(e, &["from", "counter", "count"])?;
                let c = self.counter(&e["counter"])?;
                match (one(&e["from"])?, self.num(&e["count"])?) {
                    (One::This, Num::Fixed(n)) => Op::Uncounter(c, n as u8),
                    _ => return Err("removes counters".into()),
                }
            }
            "DoubleCounters" => {
                only(e, &["on", "counter"])?;
                if !e["counter"].is_null() && e["counter"] != "PlusOnePlusOne" {
                    return Err("doubles other counters".into());
                }
                Op::Double(self.sel(&e["on"])?, e["counter"].is_null())
            }
            "CreateTokens" => {
                only(e, &["player", "token", "count", "tapped", "attached_to"])?;
                if let Ok(("Object", to)) = variant(&e["attached_to"]) {
                    if e["player"] != "Controller"
                        || e["count"] != serde_json::json!({"Fixed": 1})
                        || e["tapped"] == true
                    {
                        return Err("some tokens attached to something".into());
                    }
                    ops.push(Op::TokenOn(self.add_json(&e["token"])?, self.sel(to)?));
                    return Ok(());
                }
                if !e["attached_to"].is_null() {
                    return Err(format!("attached_to: {}", e["attached_to"]));
                }
                Op::Tokens {
                    card: self.add_json(&e["token"])?,
                    n: self.num(&e["count"])?,
                    of: player(&e["player"])?,
                    tapped: e["tapped"] == true,
                }
            }
            "CreateTokenCopies" => {
                only(
                    e,
                    &["of", "count", "extra", "extra_subtypes", "except", "player"],
                )?;
                only(
                    &e["except"],
                    &["power_toughness", "add_types", "add_subtypes"],
                )?;
                let (kw, holder) = self.holder(&list(&e["extra"]).collect::<Vec<_>>())?;
                let except = &e["except"];
                let size = &except["power_toughness"];
                let side = |i: usize| size[i].as_i64().unwrap_or(0) as i32;
                let change = Change {
                    kw,
                    holder,
                    add_types: types(&except["add_types"])?,
                    add_subtypes: self.subtypes(&e["extra_subtypes"])?
                        | self.subtypes(&except["add_subtypes"])?,
                    size: (!size.is_null()).then(|| (side(0), side(1))),
                    ..Change::default()
                };
                Op::Copies {
                    of: self.sel(&e["of"])?,
                    n: self.num(&e["count"])?,
                    except: intern(&mut self.changes, change),
                    by: match &e["player"] {
                        Value::Null => Sel::You,
                        p => player(p)?,
                    },
                }
            }
            "EntersWith" => {
                only(e, &["what", "changes"])?;
                *entering = Some(self.change(&e["changes"])?);
                return Ok(());
            }
            "PutOntoBattlefield" => {
                only(e, &["what", "owner_controls", "tapped", "counters"])?;
                let mut entry = Entry {
                    owner_controls: e["owner_controls"] == true,
                    tapped: e["tapped"] == true,
                    p1: 0,
                    own: None,
                    change: entering.take(),
                };
                for c in list(&e["counters"]) {
                    match (self.counter(&c[0])?, self.num(&c[1])?) {
                        (Counter::P1, Num::Fixed(n)) => entry.p1 = n as u8,
                        (Counter::Own(k), n) => entry.own = Some((k, n)),
                        (c, _) => return Err(format!("enters with {c:?}")),
                    }
                }
                let what = self.sel(&e["what"])?;
                Op::Enter(what, intern(&mut self.entries, entry))
            }
            "MayPlay" => {
                only(e, &["what", "choose", "until", "cast_only", "terms"])?;
                let terms = &e["terms"];
                only(
                    terms,
                    &["player", "any_mana", "exiled_instead_of_graveyard"],
                )?;
                // Those of a player whose the target is.
                let owners = !terms["player"].is_null();
                if owners && !matches!(variant(&terms["player"])?, ("OwnerOfTarget", _)) {
                    return Err("another player may play".into());
                }
                Op::MayPlay {
                    any_mana: terms["any_mana"] == true,
                    exiled: terms["exiled_instead_of_graveyard"] == true,
                    owners,
                    what: self.sel(&e["what"])?,
                    choose: match &e["choose"] {
                        Value::Null => false,
                        n if *n == 1 => true,
                        n => return Err(format!("choose {n} to play")),
                    },
                    until: match e["until"].as_str() {
                        Some("EndOfTurn") => Until::EndOfTurn,
                        Some("EndOfYourNextTurn") => Until::EndOfYourNextTurn,
                        Some("WhileExiled") => Until::There,
                        _ => return Err(format!("until {}", e["until"])),
                    },
                    cast_only: e["cast_only"] == true,
                }
            }
            "GainFlashbackForManaCost" => {
                only(e, &["what"])?;
                Op::Flashback(self.sel(&e["what"])?)
            }
            "ChooseCards" => {
                only(
                    e,
                    &[
                        "chooser",
                        "from",
                        "filter",
                        "min",
                        "max",
                        "destination",
                        "rest",
                        "together",
                    ],
                )?;
                // As many of them as {X}, if there are.
                let x = e["together"] == serde_json::json!([{"AtMost": "X"}])
                    && e["min"] == e["max"]
                    && list(&e["filter"]["all"]).next().is_none();
                if !x && list(&e["together"]).next().is_some() {
                    return Err(format!("together: {}", e["together"]));
                }
                if e["chooser"] != "Controller" {
                    return Err("another player chooses cards".into());
                }
                // It finds any card, so it has to (701.23d).
                if e["from"] == "Library" {
                    if e["min"] != e["max"]
                        || e["rest"] != "ShuffleLibrary"
                        || list(&e["filter"]["all"]).next().is_some()
                    {
                        return Err("chooses from a library".into());
                    }
                    ops.push(Op::Search {
                        what: self.filter(&e["filter"])?,
                        max: Num::Fixed(index(&e["max"])? as i32),
                        must: true,
                        apart: false,
                        to: place(&e["destination"])?,
                    });
                    return Ok(());
                }
                let from = match variant(&e["from"])? {
                    ("TopOfLibrary", n) => From::Top(Num::Fixed(index(n)? as i32)),
                    ("TopOfLibraryAmount", n) => From::Top(self.num(n)?),
                    ("Graveyard", _) => From::Graveyard,
                    ("Those", t) if t["Called"] == *self.called => From::Named,
                    ("HandOf", p) => match player(p)? {
                        Sel::Target(n) => From::HandOf(n),
                        Sel::You => From::Hand,
                        _ => return Err("whose hand".into()),
                    },
                    (other, _) => return Err(format!("chooses from {other}")),
                };
                Op::Choose {
                    from,
                    what: self.filter(&e["filter"])?,
                    min: if x { AS_X } else { index(&e["min"])? },
                    max: match x {
                        true => AS_X,
                        false => e["max"].as_u64().ok_or("max")?.min(99) as u8,
                    },
                    to: place(&e["destination"])?,
                    rest: rest(&e["rest"])?,
                }
            }
            "Search" => {
                only(e, &["filter", "max", "destination", "shuffle", "together"])?;
                let apart = e["together"] == serde_json::json!(["DifferentNames"]);
                if !apart && list(&e["together"]).next().is_some() {
                    return Err(format!("searches for {}", e["together"]));
                }
                let max = self.num(&e["max"])?;
                let f = self.filter(&e["filter"])?;
                Op::Search {
                    what: f,
                    max,
                    apart,
                    // Rules 701.23b, 701.23d.
                    must: self.filters[f as usize]
                        == Filter {
                            zone: In::Library,
                            ..SAME
                        },
                    to: place(&e["destination"])?,
                }
            }
            "RevealUntil" => {
                only(e, &["player", "filter", "destination", "rest"])?;
                Op::RevealUntil {
                    of: player(&e["player"])?,
                    what: self.filter(&e["filter"])?,
                    to: place(&e["destination"])?,
                    rest: rest(&e["rest"])?,
                }
            }
            "SeparatePiles" => {
                only(
                    e,
                    &[
                        "from",
                        "chooser",
                        "chosen",
                        "other",
                        "face_down_pile",
                        "piles",
                    ],
                )?;
                let ("TopOfLibrary", n) = variant(&e["from"])? else {
                    return Err("piles".into());
                };
                if e["chooser"] != "EachOpponent"
                    || e["chosen"] != "Hand"
                    || e["other"] != "Graveyard"
                    || !(e["piles"].is_null() || e["piles"] == 2)
                {
                    return Err("piles".into());
                }
                Op::Piles(index(n)?)
            }
            "Attach" => {
                only(e, &["what", "to"])?;
                if e["what"] != "This" {
                    return Err("attaches another".into());
                }
                Op::Attach(one(&e["to"])?)
            }
            "Fight" => {
                only(e, &["a", "b"])?;
                Op::Fight(one(&e["a"])?, one(&e["b"])?)
            }
            "ChooseObjects" => {
                only(e, &["chooser", "filter", "count", "up_to"])?;
                if e["chooser"] != "Controller" {
                    if e["up_to"] == true {
                        return Err("another player chooses up to so many".into());
                    }
                    ops.push(Op::PickBy(
                        player(&e["chooser"])?,
                        self.filter(&e["filter"])?,
                        self.num(&e["count"])?,
                    ));
                    return Ok(());
                }
                Op::Pick(
                    self.filter(&e["filter"])?,
                    self.num(&e["count"])?,
                    e["up_to"] == true,
                )
            }
            "BecomePrepared" => Op::Prepare(self.sel(e)?),
            "Unprepare" => Op::Unprepare(self.sel(e)?),
            "PlayerSacrifices" => {
                only(e, &["player", "filter", "count"])?;
                let f = self.filter(&e["filter"])?;
                let mut f = self.filters[f as usize];
                // What each player controls.
                f.controller = Who::Any;
                let f = intern(&mut self.filters, f);
                Op::Sacrifice(player(&e["player"])?, f, self.num(&e["count"])?)
            }
            "Sacrifice" => {
                only(e, &["what", "player"])?;
                if e["player"] != "Controller" {
                    return Err("another player sacrifices it".into());
                }
                Op::SacrificeThese(self.sel(&e["what"])?)
            }
            "PutIntoLibrary" => {
                only(e, &["what", "position"])?;
                if let ("TopOfLibrary", t) = variant(&e["what"])? {
                    only(t, &["of", "count"])?;
                    if t["of"] != "Controller" || e["position"] != "BottomInAnyOrder" {
                        return Err("the top of a library elsewhere".into());
                    }
                    ops.push(Op::TopToBottom(self.num(&t["count"])?));
                    return Ok(());
                }
                let what = self.sel(&e["what"])?;
                match e["position"].as_str() {
                    Some("Shuffled") => Op::Shuffle(what),
                    Some("Top") => Op::PutOnTop(what),
                    Some("TopInAnyOrder") => Op::PutOnTopInOrder(what),
                    Some("Bottom") if matches!(what, Sel::Target(_) | Sel::This) => {
                        Op::PutOnBottom(what)
                    }
                    Some("OwnerChooses") => Op::TopOrBottom(what),
                    Some("BottomInRandomOrder") => Op::PutOnBottomAtRandom(what),
                    _ => return Err(format!("into library {}", e["position"])),
                }
            }
            "GainControl" => {
                only(e, &["what", "player", "until_end_of_turn"])?;
                Op::Control(
                    self.sel(&e["what"])?,
                    player(&e["player"])?,
                    e["until_end_of_turn"] == true,
                )
            }
            "CreateEmblem" => {
                only(e, &["abilities", "player"])?;
                if e["player"] != "Controller" {
                    return Err("another player's emblem".into());
                }
                let mut c = Card {
                    name: "Emblem".into(),
                    token: true,
                    ..Card::default()
                };
                self.abilities(&mut c, &list(&e["abilities"]).cloned().collect::<Vec<_>>())?;
                self.cards.push(c);
                Op::Emblem(self.cards.len() as u16 - 1)
            }
            "Delayed" => {
                only(e, &["at", "effect", "this_turn"])?;
                if e["this_turn"] == true && e["at"]["YouNextCast"].is_null() {
                    return Err("later this turn".into());
                }
                match variant(&e["at"])? {
                    ("NextEndStep", _) => {
                        let mut effect = e["effect"].clone();
                        let about = if mentions(&effect, "Called") {
                            if mentions(&effect, "Triggering") {
                                return Err("later, about two things".into());
                            }
                            about_it(&mut effect, &self.called)?;
                            Some(One::Named)
                        } else {
                            None
                        };
                        Op::Delay(self.text(&Value::Null, &effect, None)?, about)
                    }
                    ("NextTime", on)
                        if *on
                            == serde_json::json!({"AnyOf": [
                                {"On": {"kind": "StepBegan", "when": [{"Step": "PrecombatMain"}, {"Player": "You"}]}},
                                {"On": {"kind": "StepBegan", "when": [{"Step": "PostcombatMain"}, {"Player": "You"}]}}]}) =>
                    {
                        if mentions(&e["effect"], "Called") {
                            return Err("later, about what was named".into());
                        }
                        Op::DelayToMain(self.text(&Value::Null, &e["effect"], None)?)
                    }
                    ("YouNextCast", f)
                        if f["all"] == serde_json::json!([{"Type": ["Instant", "Sorcery"]}])
                            && e["effect"]["CopySpell"]["count"]
                                == serde_json::json!({"Fixed": 1}) =>
                    {
                        self.add_text(Text {
                            ops: [Op::CopySpell(Num::Fixed(1))].into(),
                            ..Text::default()
                        });
                        Op::Watch(self.texts.len() as u16 - 1)
                    }
                    // As if an emblem had the ability until then.
                    ("WheneverUntilYourNextTurn", on) => {
                        let ability = serde_json::json!({"Triggered": {"trigger": on, "effect": e["effect"]}});
                        let mut c = Card {
                            name: self.adding.clone(),
                            token: true,
                            fades: true,
                            ..Card::default()
                        };
                        self.abilities(&mut c, &[ability])?;
                        self.cards.push(c);
                        Op::Emblem(self.cards.len() as u16 - 1)
                    }
                    // Rule 605.1b: it's a mana ability.
                    ("TapsForManaThisTurn", x) => {
                        only(x, &["who", "what"])?;
                        let ("ProduceMana", m) = variant(&e["effect"])? else {
                            return Err("later: TapsForManaThisTurn".into());
                        };
                        only(m, &["mana"])?;
                        let (true, ("Fixed", m)) = (x["who"] == "You", variant(&m["mana"])?) else {
                            return Err("later: TapsForManaThisTurn".into());
                        };
                        Op::TapsForMore(self.filter(&x["what"])?, amounts(m)?)
                    }
                    (other, _) => return Err(format!("later: {other}")),
                }
            }
            "CopySpell" => {
                only(e, &["spells", "count", "except", "copy_targets"])?;
                only(&e["except"], &[])?;
                if let Ok(("Target", n)) = variant(&e["spells"]) {
                    if e["count"] != serde_json::json!({"Fixed": 1}) {
                        return Err("copies a target more than once".into());
                    }
                    let same = !e["copy_targets"].is_null();
                    ops.push(Op::CopyTarget(index(n)?, same));
                    return Ok(());
                }
                if e["spells"] != "Triggering" {
                    return Err("copies a spell".into());
                }
                // Those it's about have none.
                if !e["copy_targets"].is_null() {
                    self.same_targets = true;
                }
                let n = match variant(&e["count"])? {
                    ("CountEvents", c)
                        if !matches!(self.num(&e["count"]), Ok(Num::CastBefore(_))) =>
                    {
                        let (kind, ev) = self.event(&c["event"])?;
                        let spells = Filter {
                            zone: In::Stack,
                            types: ty::INSTANT | ty::SORCERY,
                            ..SAME
                        };
                        if kind != "SpellCast"
                            || !ev.before
                            || ev.player != Some(Who::You)
                            || ev.object.map(|f| self.filters[f as usize]) != Some(spells)
                        {
                            return Err("counts events".into());
                        }
                        // Counted as it triggers.
                        Num::Event
                    }
                    _ => self.num(&e["count"])?,
                };
                Op::CopySpell(n)
            }
            "CastAnyNumber" => {
                only(e, &["what", "free"])?;
                let ok = serde_json::json!({"Matching": {"zone": "Exile", "all": [{"Is": {"Called": "exiled"}}]}});
                let named = serde_json::json!({"Matching": {"zone": "Exile", "all": [{"Is": {"Called": self.called}}]}});
                if e["free"] != true || e["what"] != ok && e["what"] != named {
                    return Err("casts others".into());
                }
                Op::CastNamed
            }
            "CastCopiesWithTotalManaValue" => {
                only(e, &["what", "max_total"])?;
                let Num::Fixed(n) = self.num(&e["max_total"])? else {
                    return Err("casts copies".into());
                };
                if e["what"]["Called"] != *self.called {
                    return Err("casts copies".into());
                }
                Op::CastCopies(n as u8)
            }
            "CastIfAble" => {
                only(
                    e,
                    &[
                        "what",
                        "player",
                        "optional",
                        "free",
                        "exiled_instead_of_graveyard",
                    ],
                )?;
                let one = |x: &Value| {
                    // One of those named that's like this.
                    let all = x["Matching"]["all"].as_array()?;
                    let named = all.first()?["Is"]["Called"].as_str()? == self.called;
                    let [f] = &all.get(1)?["AnyOf"].as_array()?[..] else {
                        return None;
                    };
                    let there = x["Matching"]["zone"] == "Exile" && all.len() == 2;
                    (named && there).then(|| f.clone())
                };
                if let Some(f) = one(&e["what"])
                    && e["player"] == "Controller"
                    && e["optional"] == true
                    && e["free"] == true
                    && e["exiled_instead_of_graveyard"] != true
                {
                    ops.push(Op::CastOne(self.filter(&f)?));
                    return Ok(());
                }
                if let ("Target", n) = variant(&e["what"])?
                    && e["player"] == "Controller"
                    && e["optional"] == true
                    && e["free"] == true
                {
                    ops.push(Op::CastTarget(
                        index(n)?,
                        e["exiled_instead_of_graveyard"] == true,
                    ));
                    return Ok(());
                }
                only(e, &["what", "player", "optional"])?;
                if e["what"]["Called"] != *self.called
                    || e["player"] != "Controller"
                    || e["optional"] != true
                {
                    return Err("casts something".into());
                }
                Op::CastIt
            }
            "ChangeTargetOfTarget" => {
                only(e, &["target"])?;
                Op::Retarget(index(&e["target"])?)
            }
            "ReflexiveTrigger" => {
                if mentions(&e["effect"], "Called") {
                    return Err("a reflexive trigger about what was named".into());
                }
                only(e, &["targets", "effect"])?;
                // What its targets go by is asked again as it resolves, when
                // something else may have been named.
                let mut targets = e["targets"].clone();
                let about = mentions(&targets, "Called").then_some(One::Named);
                if about.is_some() {
                    if mentions(e, "Triggering") {
                        return Err("when you do, about two things".into());
                    }
                    about_it(&mut targets, &self.called)?;
                }
                Op::Reflexive(self.text(&targets, &e["effect"], None)?, about)
            }
            "ProduceMana" => {
                only(e, &["mana", "persistent", "restriction"])?;
                let r = &e["restriction"];
                match variant(&e["mana"])? {
                    ("Fixed", m) if r.is_null() => Op::Mana(amounts(m)?, e["persistent"] == true),
                    ("Fixed", m) if e["persistent"] != true => {
                        only(r, &["spells"])?;
                        Op::ManaFor(amounts(m)?, self.filter(&r["spells"])?)
                    }
                    ("ChoiceCounted", m) if r.is_null() && e["persistent"] != true => {
                        only(m, &["options", "count"])?;
                        let of = colors(&m["options"])?;
                        if of.count_ones() != 1 {
                            return Err("adds mana of a choice".into());
                        }
                        Op::ManaOf(of.trailing_zeros() as u8, self.num(&m["count"])?)
                    }
                    ("Choice", m)
                        if r.is_null()
                            && e["persistent"] != true
                            && colors(&m["options"])? == 31
                            && m["count"] == 1 =>
                    {
                        Op::ManaAny
                    }
                    _ => return Err("adds mana of a choice".into()),
                }
            }
            "AdditionalCombatPhase" => {
                only(e, &[])?;
                Op::AnotherCombat
            }
            "EndTheTurn" => Op::EndTurn,
            "WinGame" => {
                only(e, &["player"])?;
                Op::Win(player(&e["player"])?)
            }
            "LoseGame" => {
                only(e, &["player"])?;
                Op::LoseGame(player(&e["player"])?)
            }
            other => return Err(format!("effect {other}")),
        };
        ops.push(op);
        Ok(())
    }

    /// What a player may be asked to pay as something resolves.
    fn resolution_cost(&mut self, v: &Value) -> Res<Price> {
        let mut p = Price::default();
        match variant(v)? {
            ("Mana", m) => {
                only(m, &["mana", "life"])?;
                p.mana = cost(&m["mana"])?;
                p.life = m["life"].as_u64().unwrap_or(0) as u8;
            }
            ("Sacrifice", s) => {
                only(s, &["filter"])?;
                let f = self.filter(&s["filter"])?;
                let mut f = self.filters[f as usize];
                f.controller = Who::Any;
                p.sacrifice = Some(intern(&mut self.filters, f));
                p.sacrifices = 1;
            }
            ("SacrificeSeveral", s) => {
                only(s, &["filter", "count"])?;
                let f = self.filter(&s["filter"])?;
                if self.filters[f as usize].controller != Who::Any {
                    return Err("whose permanents are sacrificed".into());
                }
                p.sacrifice = Some(f);
                p.sacrifices = index(&s["count"])?;
            }
            ("Discard", d) => {
                only(d, &["count"])?;
                p.discard = index(&d["count"])?;
            }
            (other, _) => return Err(format!("pays {other}")),
        }
        Ok(p)
    }

    fn add_text(&mut self, text: Text) {
        // The first one is that of permanent spells too: it asks nothing.
        if self.texts.is_empty()
            && (text.counts || text.condition.is_some() || !text.targets.is_empty())
        {
            self.texts.push(Text::default());
        }
        self.texts.push(text);
    }

    fn text(&mut self, targets: &Value, effect: &Value, condition: Option<Cond>) -> Res<u16> {
        let aims_by_x = says_x(targets);
        let targets = self.specs(targets)?;
        let mut ops = vec![];
        // It may be part of another's.
        let outer = (self.damages, self.counting);
        (self.damages, self.counting) = (0, false);
        self.effect(effect, &mut ops, &mut None)?;
        let counts = self.counting;
        (self.damages, self.counting) = outer;
        self.add_text(Text {
            targets,
            ops: ops.into(),
            condition,
            counts,
            aims_by_x,
        });
        Ok(self.texts.len() as u16 - 1)
    }

    /// The text of `v`, or that of each of its modes.
    fn modes(&mut self, v: &Value, condition: Option<Cond>) -> Res<(Box<[u16]>, bool)> {
        if v["modes"].as_array().is_none_or(|m| m.is_empty()) {
            return Ok((
                [self.text(&v["targets"], &v["effect"], condition)?].into(),
                false,
            ));
        }
        let mut out = vec![];
        for m in list(&v["modes"]) {
            only(m, &["targets", "effect"])?;
            out.push(self.text(&m["targets"], &m["effect"], condition)?);
        }
        Ok((out.into(), true))
    }

    /// The texts of each set of modes that may be chosen of `v` (700.2d), and
    /// which those are.
    #[expect(clippy::type_complexity)]
    fn sets(&mut self, v: &Value, condition: Option<Cond>) -> Res<(Box<[u16]>, Box<[Box<[u8]>]>)> {
        let modes: Vec<&Value> = list(&v["modes"]).collect();
        let most = index(&v["choose"])? as u32;
        let least = match &v["choose_min"] {
            Value::Null => most,
            n => index(n)? as u32,
        };
        if modes.len() > 5 || least == 0 {
            return Err(format!("chooses {most} of {} modes", modes.len()));
        }
        // Each in the order they're printed in, again if it may be.
        let again = v["same_mode_repeatable"] == true;
        let mut sets: Vec<Box<[u8]>> = vec![];
        let mut longer: Vec<Vec<u8>> = vec![vec![]];
        for n in 1..=most {
            let last = std::mem::take(&mut longer);
            for set in last {
                let from = set.last().map_or(0, |k| k + !again as u8);
                for k in from..modes.len() as u8 {
                    longer.push(set.iter().copied().chain([k]).collect());
                }
            }
            if n >= least {
                sets.extend(longer.iter().map(|set| set.clone().into()));
            }
        }
        sets.sort();
        if sets.len() > 32 {
            return Err(format!("{} sets of modes", sets.len()));
        }
        let mut texts = vec![];
        for set in &sets {
            let (mut targets, mut effects) = (vec![], vec![]);
            for &k in set {
                let m = modes[k as usize];
                only(m, &["targets", "effect", "cost"])?;
                let mut effect = m["effect"].clone();
                if !targets.is_empty() {
                    later(&mut effect, targets.len() as u64)?;
                }
                for (n, t) in list(&m["targets"]).enumerate() {
                    let mut t = t.clone();
                    if n == 0 {
                        // Another instance of the word "target" (115.3).
                        t["separate_word"] = Value::Bool(true);
                    }
                    let first = [
                        "different_controller_from",
                        "same_zone_as",
                        "attached_to_target",
                    ];
                    if !targets.is_empty() && first.iter().any(|of| !t[of].is_null()) {
                        return Err("modes with targets that go together".into());
                    }
                    targets.push(t);
                }
                effects.push(effect);
            }
            if targets.len() > TARGETS {
                return Err("modes with many targets".into());
            }
            let all = serde_json::json!({"Sequence": effects});
            texts.push(self.text(&Value::Array(targets), &all, condition)?);
        }
        Ok((texts.into(), sets.into()))
    }

    fn triggered(&mut self, t: &Value) -> Res<Triggered> {
        only(
            t,
            &[
                "trigger",
                "targets",
                "effect",
                "condition",
                "modes",
                "choose",
                "modes_once",
                "choose_up_to",
                "once_per_turn",
                "ward",
                "functions_in",
            ],
        )?;
        let mut other = None;
        let some = t["trigger"]["OneOrMore"].is_object();
        let (on, or, condition) = match variant(&t["trigger"])? {
            ("On" | "OneOrMore", e) => (e, None, None),
            ("DiscardsOneOrMore", x) => {
                only(x, &["who"])?;
                other = Some(When::DiscardsSome(who(&x["who"])?));
                (x, None, None)
            }
            ("DiscardThis", x) => {
                other = Some(When::IsDiscarded);
                (x, None, None)
            }
            ("AttacksPlayerAlone", f) => {
                other = Some(When::AttacksAlone(self.filter(f)?));
                (f, None, None)
            }
            ("AttacksPlayer", x) => {
                only(x, &["attacker", "defender"])?;
                if x["attacker"] != "Any" {
                    return Err("whose creatures attack".into());
                }
                other = Some(When::IsAttacked(who(&x["defender"])?));
                (x, None, None)
            }
            ("Blocks", x) => {
                only(x, &["what"])?;
                other = Some(When::Blocks(self.filter(&x["what"])?));
                (x, None, None)
            }
            ("AnyOf", two) => {
                let (Ok(("On", a)), Ok(("On", b)), None) =
                    (variant(&two[0]), variant(&two[1]), two.get(2))
                else {
                    return Err("trigger AnyOf".into());
                };
                (a, Some(self.when(b)?), None)
            }
            ("While", w) => {
                only(w, &["trigger", "condition"])?;
                let ("On", e) = variant(&w["trigger"])? else {
                    return Err(format!("trigger {}", w["trigger"]));
                };
                (e, None, Some(self.cond(&w["condition"])?))
            }
            (other, _) => return Err(format!("trigger {other}")),
        };
        let optional = t["choose_up_to"] == true;
        if optional && (several(t) || list(&t["modes"]).next().is_none()) {
            return Err("chooses up to so many modes".into());
        }
        let from_graveyard = match &t["functions_in"] {
            // Where it is by then.
            Value::Null => other == Some(When::IsDiscarded),
            z if z == "Graveyard" => true,
            z => return Err(format!("functions in {z}")),
        };
        let when = match other {
            Some(w) => w,
            None => self.when(on)?,
        };
        let cond = self.condition(&t["condition"])?;
        let (modes, modal, sets) = if several(t) {
            if t["modes_once"] == true {
                return Err("chooses several modes once".into());
            }
            let (modes, sets) = self.sets(t, cond)?;
            (modes, true, sets)
        } else {
            let (modes, modal) = self.modes(t, cond)?;
            (modes, modal, [].into())
        };
        Ok(Triggered {
            when,
            or,
            condition,
            modes,
            modal,
            sets,
            modes_once: t["modes_once"] == true,
            once_per_turn: t["once_per_turn"] == true,
            some,
            optional,
            from_graveyard,
        })
    }

    fn when(&mut self, v: &Value) -> Res<When> {
        let (kind, e) = self.event(v)?;
        let died = e.from.as_deref() == Some("Battlefield") && e.to.as_deref() == Some("Graveyard");
        let zones = e.from.is_some() || e.to.is_some();
        let said = [
            e.object.is_some(),
            e.player.is_some(),
            e.step.is_some(),
            zones,
            e.source.is_some(),
            e.combat.is_some(),
            e.nth.is_some(),
            e.at_least.is_some(),
            e.counter.is_some(),
            e.before,
            e.loyalty,
        ];
        // Everything the event says must be in what it's compiled to.
        let says = |fields: &[usize]| {
            said.iter()
                .enumerate()
                .all(|(i, s)| !s || fields.contains(&i))
        };
        Ok(match (kind.as_str(), e.object, e.player) {
            ("Entered", Some(f), None) if says(&[0]) => When::Enters(f),
            ("Attacked", Some(f), None) if says(&[0]) => When::Attacks(f),
            ("Attacked", None, Some(p)) if says(&[1, 7]) => {
                When::PlayerAttacks(p, e.at_least.unwrap_or(1))
            }
            ("ZoneChange", Some(f), None) if died && says(&[0, 3]) => When::Dies(f),
            ("ZoneChange", Some(f), None)
                if e.from.as_deref() == Some("Graveyard") && e.to.is_none() && says(&[0, 3]) =>
            {
                When::LeavesGraveyard(f)
            }
            ("SpellCast", Some(f), Some(p)) if says(&[0, 1, 6]) => {
                let nth = match e.nth {
                    None => None,
                    Some(n) => {
                        let of = self.kind_of_spell(f, None);
                        Some((of.ok_or("the first of some spells")?, n))
                    }
                };
                When::Casts(p, f, nth)
            }
            ("Scried", None, Some(p)) if says(&[1]) => When::Scries(p),
            ("Surveilled", None, Some(p)) if says(&[1]) => When::Surveils(p),
            ("AbilityActivated", None, Some(p)) if says(&[1, 10]) && e.loyalty => When::Loyalty(p),
            ("LifeGained", None, Some(p)) if says(&[1, 6]) => {
                When::GainsLife(p, e.nth.unwrap_or(0))
            }
            ("LifeLost", None, Some(p)) if says(&[1]) => When::LosesLife(p),
            ("Drew", None, Some(p)) if says(&[1, 6]) => When::Draws(p, e.nth.unwrap_or(0)),
            ("Discarded", None, Some(p)) if says(&[1]) => When::Discards(p),
            ("PlayersDealtCombatDamage", None, Some(p)) if says(&[1]) => When::CombatDamageTo(p),
            ("Targeted", Some(f), Some(Who::Opponent)) if says(&[0, 1]) && self.itself(f) => {
                When::Targeted
            }
            // There's one such phase in a turn here.
            ("StepBegan", None, Some(p))
                if e.step == Some(Step::PostcombatMain) && e.nth == Some(1) && says(&[1, 2, 6]) =>
            {
                When::Step(Step::PostcombatMain, p)
            }
            ("StepBegan", None, Some(p)) if says(&[1, 2]) && e.step.is_some() => {
                When::Step(e.step.unwrap(), p)
            }
            ("DamageDealt", None, Some(p)) if says(&[1, 4, 5]) && e.source.is_some() => {
                When::HitsPlayer(e.source.unwrap(), e.combat, p)
            }
            ("SourceDealtDamage", None, None)
                if says(&[4, 5]) && e.source.is_some() && e.combat == Some(true) =>
            {
                When::DealsCombatDamage(e.source.unwrap())
            }
            ("RecipientDealtDamage", Some(f), None) if says(&[0]) => When::IsDealtDamage(f),
            ("Tapped", Some(f), None) if says(&[0]) => When::Taps(f),
            ("Untapped", Some(f), None) if says(&[0]) => When::Untaps(f),
            ("Sacrificed", Some(f), None) if says(&[0]) => When::Sacrificed(f),
            ("CountersPut", Some(f), Some(p)) if says(&[0, 1, 8]) && e.counter.is_some() => {
                When::Counters(f, e.counter.unwrap(), p)
            }
            _ => return Err(format!("trigger {kind}")),
        })
    }

    fn price(&mut self, costs: &Value) -> Res<Price> {
        Ok(self.price_from(costs)?.0)
    }

    /// And whether it's paid from a hand (602.5).
    fn price_from(&mut self, costs: &Value) -> Res<(Price, bool)> {
        let mut p = Price::default();
        let mut from_hand = false;
        for k in list(costs) {
            match variant(k)? {
                (kind, f) if kind.ends_with("Matching") && says_x(f) => {
                    return Err("a cost of something that {X} says".into());
                }
                ("Mana", m) => p.mana = cost(m)?,
                ("Tap", _) => p.tap = true,
                ("SacrificeThis", _) => p.sacrifice_this = true,
                ("ExileThis", _) => p.exile_this = true,
                ("ReturnThisToHand", _) => p.return_this = true,
                ("DiscardThis", _) => p.discard_this = true,
                ("DiscardCard", _) if p.discard_of.is_none() => p.discard += 1,
                ("DiscardMatching", f) if p.discard == 0 => {
                    p.discard = 1;
                    p.discard_of = Some(self.filter(f)?);
                }
                ("ExileThisFromHand", _) => {
                    p.exile_this = true;
                    from_hand = true;
                }
                ("LoyaltyMinusX", _) => {
                    p.loyalty = Some(0);
                    p.minus_x = true;
                }
                ("SacrificeMatching", f) => self.sacrifice_too(&mut p, f)?,
                ("ExileMatching", f) if p.exile.is_none() => {
                    p.exile = Some(self.filter(f)?);
                    p.exiles = 1;
                }
                ("ExileAnyNumber", x)
                    if x["together"]
                        == serde_json::json!([{"AtLeast": {"Fixed": 1}}, {"AtMost": {"Fixed": 1}}]) =>
                {
                    only(x, &["filter", "together"])?;
                    p.exile = Some(self.filter(&x["filter"])?);
                    p.exiles = 1;
                }
                ("ReturnMatching", x) => {
                    only(x, &["filter", "count"])?;
                    p.exile = Some(self.filter(&x["filter"])?);
                    p.exiles = index(&x["count"])?;
                    p.returns = true;
                }
                ("PayLife", n) => p.life = index(n)?,
                ("TapMatching", t) if p.tap_others.is_none() => {
                    only(t, &["filter", "count"])?;
                    p.tap_others = Some((self.filter(&t["filter"])?, index(&t["count"])?));
                }
                ("Crew", n) => p.crew = index(n)?,
                ("Loyalty", n) => p.loyalty = Some(n.as_i64().ok_or("loyalty")? as i8),
                ("RemoveCounters", c) => {
                    only(c, &["counter", "count"])?;
                    p.remove = Some((self.counter(&c["counter"])?, index(&c["count"])?));
                }
                ("PutCounter", c) => {
                    only(c, &["counter", "count"])?;
                    p.put = Some((self.counter(&c["counter"])?, index(&c["count"])?));
                }
                ("RemoveCountersFrom", c) => {
                    only(c, &["from", "count"])?;
                    let Num::Fixed(n) = self.num(&c["count"])? else {
                        return Err("removes an amount of counters".into());
                    };
                    p.remove_from = Some((self.filter(&c["from"])?, n as u8));
                }
                (other, _) => return Err(format!("cost {other}")),
            }
        }
        one_pick(&p)?;
        Ok((p, from_hand || p.discard_this))
    }

    /// One more permanent such as `f` is about to sacrifice.
    fn sacrifice_too(&mut self, p: &mut Price, f: &Value) -> Res<()> {
        let f = self.filter(f)?;
        if p.sacrifice.is_some_and(|x| x != f) {
            return Err("sacrifices things of two kinds".into());
        }
        p.sacrifice = Some(f);
        p.sacrifices += 1;
        Ok(())
    }

    fn mana_ability(&mut self, index: usize, t: &Value) -> Res<ManaAbility> {
        only(t, &["costs", "effect", "mana_ability", "once_per_turn"])?;
        let ("ProduceMana", m) = variant(&t["effect"])? else {
            return Err("mana ability".into());
        };
        only(m, &["mana", "restriction", "rider"])?;
        let makes = match variant(&m["mana"])? {
            ("Fixed", m) => {
                let each = amounts(m)?;
                match each.iter().filter(|n| **n > 0).count() {
                    1 => {
                        let c = each.iter().position(|n| *n > 0).unwrap();
                        Makes::One(1 << c, Num::Fixed(each[c] as i32))
                    }
                    _ => Makes::Fixed(each),
                }
            }
            ("Choice", m) => {
                only(m, &["options", "count"])?;
                Makes::One(
                    colors(&m["options"])?,
                    Num::Fixed(crate::compile::index(&m["count"])? as i32),
                )
            }
            ("ChoiceCounted", m) => {
                only(m, &["options", "count"])?;
                Makes::One(colors(&m["options"])?, self.num(&m["count"])?)
            }
            ("ChosenColor", m) if m["count"] == 1 || m["count"]["Fixed"] == 1 => Makes::Chosen,
            ("Per", p) => {
                only(p, &["mana", "filter"])?;
                Makes::One(
                    1 << color(p["mana"].as_str().unwrap_or(""))?,
                    Num::Count(self.filter(&p["filter"])?),
                )
            }
            (other, _) => return Err(format!("mana {other}")),
        };
        let r = &m["restriction"];
        let only_for = if r.is_null() {
            None
        } else {
            only(r, &["spells", "abilities_of", "other_costs"])?;
            let f = self.filter(&r["spells"])?;
            let any = r["abilities_of"]["zone"] == "Any"
                && list(&r["abilities_of"]["all"]).next().is_none();
            if (r["other_costs"] == true) != any {
                return Err("mana for other costs".into());
            }
            if !r["abilities_of"].is_null() && !any {
                let a = self.filter(&r["abilities_of"])?;
                let same = Filter {
                    zone: In::Stack,
                    ..self.filters[a as usize]
                };
                if same != self.filters[f as usize] {
                    return Err("mana for other abilities".into());
                }
            }
            let abilities = match r["abilities_of"].is_null() {
                true => Abilities::None,
                false if any => Abilities::All,
                false => Abilities::OfSuch,
            };
            Some((f, abilities))
        };
        let rider = match &m["rider"] {
            Value::Null => None,
            r => Some(match variant(r)? {
                ("CopySpell", c) => {
                    only(c, &["spells"])?;
                    let spells = self.filter(&c["spells"])?;
                    self.add_text(Text {
                        ops: [Op::CopySpell(Num::Fixed(1))].into(),
                        ..Text::default()
                    });
                    Rider::Copied(spells, self.texts.len() as u16 - 1)
                }
                ("SpellGainsKeyword", c) if c["keyword"] == "Haste" => {
                    only(c, &["spells", "keyword"])?;
                    Rider::Haste(self.filter(&c["spells"])?)
                }
                (other, _) => return Err(format!("mana that {other}")),
            }),
        };
        // What `use_source` pays; anything else would be mana for nothing.
        let price = self.price(&t["costs"])?;
        let paid = Price {
            mana: price.mana,
            life: price.life,
            tap: price.tap,
            sacrifice_this: price.sacrifice_this,
            remove: price.remove,
            ..Price::default()
        };
        if price != paid {
            return Err("mana for more than mana, life, tapping, counters or itself".into());
        }
        // Each way is only used once for a cost.
        if !price.tap && !price.sacrifice_this && t["once_per_turn"] != true {
            return Err("mana as often as they like".into());
        }
        // One mana for another is all that `spend` looks for.
        let (costs, one) = (price.mana, matches!(makes, Makes::One(_, Num::Fixed(1))));
        if costs.total > 0 && !(one && costs.total == 1 && costs.generic == 1) {
            return Err("mana for more than {1}, or for more than one".into());
        }
        Ok(ManaAbility {
            index,
            price,
            makes,
            only_for,
            rider,
            once_per_turn: t["once_per_turn"] == true,
        })
    }

    pub fn add_json(&mut self, v: &Value) -> Res<u16> {
        let id = v["oracle_id"].as_str().map(|id| {
            if v["is_token"] != true {
                return id.to_string();
            }
            // Tokens of one name can share theirs and say different things: a
            // Goblin, and one with haste.
            let mut what = v.clone();
            what["printing"] = Value::Null;
            format!("{id} {what}")
        });
        if let Some(i) = id.as_ref().and_then(|id| self.by_id.get(id)) {
            return Ok(*i);
        }
        only(
            v,
            &[
                "oracle_id",
                "name",
                "mana_cost",
                "colors",
                "supertypes",
                "types",
                "subtypes",
                "power",
                "toughness",
                "loyalty",
                "abilities",
                "is_token",
                "is_prepare_spell",
                "prepare_spell",
                "printing",
            ],
        )?;
        let name = v["name"].as_str().unwrap_or("");
        let mut c = Card {
            name: name.into(),
            name_id: self.name(name),
            types: types(&v["types"])?,
            supers: supers(&v["supertypes"])?,
            colors: colors(&v["colors"])?,
            subtypes: self.subtypes(&v["subtypes"])?,
            token: v["is_token"] == true,
            power: v["power"].as_i64().unwrap_or(0) as i32,
            toughness: v["toughness"].as_i64().unwrap_or(0) as i32,
            loyalty: v["loyalty"].as_u64().unwrap_or(0) as u8,
            ..Card::default()
        };
        if !v["mana_cost"].is_null() {
            c.cost = cost_or_life(&v["mana_cost"], true)?;
        } else if !c.is(ty::LAND) && !c.token {
            return Err("no mana cost".into());
        }
        let outer = std::mem::replace(&mut self.adding, name.into());
        self.abilities(&mut c, v["abilities"].as_array().map_or(&[], |a| a))?;
        if c.is(ty::LAND) {
            self.mana_of_types(&mut c, v)?;
        }
        self.phyrexian(&mut c, &v["mana_cost"])?;
        if list(&v["subtypes"]).any(|x| x == "Fortification") {
            return Err("attached to a land".into());
        }
        if list(&v["subtypes"]).any(|x| x == "Role") {
            c.rules |= rule::ROLE;
            self.roles = true;
        }
        self.adding = outer;
        if !v["prepare_spell"].is_null() {
            // It has the id of the card it's on (723.2c).
            let mut spell = v["prepare_spell"].clone();
            spell["oracle_id"] = Value::Null;
            let spell = self.add_json(&spell)?;
            self.cards[spell as usize].prepare_spell = true;
            c.prepares = Some(spell);
        }
        if c.is(ty::INSTANT | ty::SORCERY) && c.modes.is_empty() {
            return Err("a spell without a text".into());
        }
        if std::mem::take(&mut self.chooses_type) {
            return Err("an ability that chooses a creature type".into());
        }
        let moment = is::TAPPED | is::ATTACKING | is::IN_COMBAT;
        c.for_a_moment = c.statics.iter().any(|x| {
            let f = &self.filters[x.filter as usize];
            x.toughness != Num::Fixed(0) && (f.is | f.isnt) & moment != 0
        });
        let i = self.cards.len() as u16;
        self.cards.push(c);
        if let Some(id) = id {
            self.by_id.insert(id, i);
        }
        Ok(i)
    }

    /// Rule 305.6: the mana abilities of its basic land types, but for those
    /// its text states too. They come after what it says.
    fn mana_of_types(&mut self, c: &mut Card, v: &Value) -> Res<()> {
        let mut mana = c.mana.to_vec();
        let mut index = list(&v["abilities"]).count();
        for of in list(&v["subtypes"]).filter_map(|t| mana_of(t.as_str()?)) {
            let ability = serde_json::json!({
                "costs": ["Tap"],
                "effect": {"ProduceMana": {"mana": {"Fixed": [of]}}},
                "mana_ability": true
            });
            let stated = list(&v["abilities"]).any(|a| {
                let a = &a["Activated"];
                a["costs"] == ability["costs"]
                    && a["effect"]["ProduceMana"]["mana"]
                        == ability["effect"]["ProduceMana"]["mana"]
            });
            if stated {
                continue;
            }
            let color = 1 << color(of)?;
            if !(mana.iter()).any(|a| matches!(a.makes, Makes::One(m, _) if m & color != 0)) {
                mana.push(self.mana_ability(index, &ability)?);
            }
            index += 1;
        }
        c.mana = mana.into();
        Ok(())
    }

    fn abilities(&mut self, c: &mut Card, abilities: &[Value]) -> Res<()> {
        let (mut activated, mut triggered, mut mana) = (vec![], vec![], vec![]);
        let (mut or_life, mut overload) = (None, None);
        let (mut statics, mut mods, mut with, mut less) = (vec![], vec![], vec![], vec![]);
        let mut with_flashback = vec![];
        let filters = self.filters.len();
        for (index, a) in abilities.iter().enumerate() {
            match variant(a)? {
                ("Keyword", k) if k == "Convoke" => c.convoke = true,
                ("Keyword", k) if k == "Paradigm" => {
                    self.paradigms += 1;
                    c.paradigm = self.paradigms;
                }
                ("Keyword", k) => {
                    let k = k.as_str().unwrap_or("");
                    c.kw |= keyword(k).ok_or_else(|| format!("keyword {k}"))?;
                }
                ("Spell", s) => {
                    only(
                        s,
                        &[
                            "targets",
                            "effect",
                            "modes",
                            "choose",
                            "choose_min",
                            "same_mode_repeatable",
                        ],
                    )?;
                    if several(s) {
                        (c.modes, c.sets) = self.sets(s, None)?;
                        c.modal = true;
                        // Rule 700.2h.
                        let each = list(&s["modes"]).map(|m| match m["cost"].is_null() {
                            true => Ok(Cost::default()),
                            false => cost(&m["cost"]),
                        });
                        let each = each.collect::<Res<Vec<Cost>>>()?;
                        if each.iter().any(|m| m.total > 0) {
                            let all = |set: &[u8]| {
                                let each = set.iter().map(|k| &each[*k as usize]);
                                let mana = each.fold(Cost::default(), |a, b| a.plus(b));
                                Price { mana, ..NO_PRICE }
                            };
                            let prices = c.sets.iter().map(|x| all(x)).collect();
                            let texts = c.modes.to_vec();
                            self.mode_prices(c, Modes::Own, texts, prices)?;
                        }
                    } else {
                        (c.modes, c.modal) = self.modes(s, None)?;
                    }
                    if std::mem::take(&mut self.chooses_type) {
                        if self.creature_types() == 0 {
                            self.subtypes(&serde_json::json!(["Shapeshifter"]))?;
                        }
                        c.as_enters = Some(AsEnters::CreatureType);
                    }
                }
                ("Triggered", t) => triggered.push(self.triggered(t)?),
                ("Activated", t)
                    if t["mana_ability"] == true && t["effect"]["Sequence"].is_null() =>
                {
                    mana.push(self.mana_ability(index, t)?)
                }
                // Rule 605.3b: a colour is chosen as it's activated.
                ("Activated", t)
                    if t["mana_ability"] == true && mentions(&t["effect"], "options") =>
                {
                    return Err("mana of a chosen colour, and more".into());
                }
                ("Activated", t) => {
                    only(
                        t,
                        &[
                            "costs",
                            "targets",
                            "effect",
                            "sorcery_speed",
                            "condition",
                            "once_per_turn",
                            "once_ever",
                            // What it's called.
                            "exhaust",
                            "from_graveyard",
                            "costs_less",
                            "mana_ability",
                        ],
                    )?;
                    if says_x(&t["condition"]) {
                        return Err("an ability that asks what {X} is".into());
                    }
                    let less = &t["costs_less"];
                    let less = (!less.is_null()).then(|| self.num(less)).transpose()?;
                    let (price, mut from_hand) = self.price_from(&t["costs"])?;
                    // "Put this card from your hand onto the battlefield."
                    let what = &t["effect"]["PutOntoBattlefield"]["what"]["Matching"];
                    from_hand |= what["zone"] == "Hand" && mentions(what, "Source");
                    if says_x(&t["costs"]) && price.mana.x == 0 && !price.minus_x {
                        return Err("X as what pays for it says".into());
                    }
                    activated.push(Activated {
                        index,
                        price,
                        less,
                        sorcery_speed: t["sorcery_speed"] == true,
                        from_graveyard: t["from_graveyard"] == true,
                        from_hand,
                        mana: t["mana_ability"] == true,
                        once_per_turn: t["once_per_turn"] == true,
                        once_ever: t["once_ever"] == true,
                        condition: self.condition(&t["condition"])?,
                        text: self.text(&t["targets"], &t["effect"], None)?,
                    });
                }
                // Rule 702.6a.
                ("Equip", m) => {
                    let yours = intern(
                        &mut self.filters,
                        Filter {
                            types: ty::CREATURE,
                            controller: Who::You,
                            ..SAME
                        },
                    );
                    self.add_text(Text {
                        targets: [spec(Target::Object(yours))].into(),
                        ops: [Op::Attach(One::Target(0))].into(),
                        ..Text::default()
                    });
                    activated.push(Activated {
                        index,
                        price: Price {
                            mana: cost(m)?,
                            ..Price::default()
                        },
                        less: None,
                        sorcery_speed: true,
                        from_graveyard: false,
                        from_hand: false,
                        mana: false,
                        once_per_turn: false,
                        once_ever: false,
                        condition: None,
                        text: self.texts.len() as u16 - 1,
                    });
                }
                ("EquipCostsLess", x) => {
                    only(x, &["cost", "less"])?;
                    let less = self.num(&x["less"])?;
                    let equip = serde_json::json!({"Equip": x["cost"]});
                    let mut equips = Card::default();
                    self.abilities(&mut equips, &[equip])?;
                    for a in equips.activated {
                        activated.push(Activated {
                            index,
                            less: Some(less),
                            ..a
                        });
                    }
                }
                // Rules 702.29a, 702.29e.
                ("Cycling", x) => {
                    only(x, &["cost", "typecycling"])?;
                    let op = match x["typecycling"].as_str() {
                        None => Op::Draw(Sel::You, Num::Fixed(1)),
                        Some("Basic land") => Op::Search {
                            what: intern(
                                &mut self.filters,
                                Filter {
                                    zone: In::Library,
                                    types: ty::LAND,
                                    supers: sup::BASIC,
                                    ..SAME
                                },
                            ),
                            max: Num::Fixed(1),
                            must: false,
                            apart: false,
                            to: Place::Hand,
                        },
                        Some(other) => return Err(format!("{other}cycling")),
                    };
                    self.add_text(Text {
                        ops: [op].into(),
                        ..Text::default()
                    });
                    activated.push(Activated {
                        index,
                        price: Price {
                            mana: cost(&x["cost"])?,
                            discard_this: true,
                            ..Price::default()
                        },
                        less: None,
                        sorcery_speed: false,
                        from_graveyard: false,
                        from_hand: true,
                        mana: false,
                        once_per_turn: false,
                        once_ever: false,
                        condition: None,
                        text: self.texts.len() as u16 - 1,
                    });
                }
                // Rules 303.4a, 702.5a.
                ("Enchant", f) => {
                    let f = self.filter(f)?;
                    c.enchants = Some(f);
                    self.add_text(Text {
                        targets: [spec(Target::Object(f))].into(),
                        ..Text::default()
                    });
                    c.modes = [self.texts.len() as u16 - 1].into();
                }
                ("Kicker", m) => c.kicker = Some(cost(m)?),
                ("Flashback", m) => {
                    let ("Mana", m) = variant(m)? else {
                        return Err("flashback".into());
                    };
                    c.flashback = Some(cost(m)?);
                }
                ("FlashbackAdditionalCost", x) => with_flashback.push(x.clone()),
                ("FlashIfPaying", m) => c.flash_for = Some(cost(m)?),
                ("AlternativeCost", x) => {
                    only(x, &["cost", "condition", "additional"])?;
                    let condition = match x["condition"].is_null() {
                        true => Cond::AtLeast(Num::Fixed(0), 0),
                        false => self.cond(&x["condition"])?,
                    };
                    if says_x(&x["additional"]) {
                        return Err("another cost that asks what {X} is".into());
                    }
                    c.alternative = Some((cost(&x["cost"])?, condition));
                    if list(&x["additional"]).next().is_some() {
                        c.alternative_price = Some(self.price(&x["additional"])?.into());
                    }
                }
                ("Overload", x) => overload = Some(x.clone()),
                ("AdditionalCost", x) if x["DiscardOrLife"].is_object() => {
                    let x = &x["DiscardOrLife"];
                    only(x, &["filter", "life"])?;
                    or_life = Some((
                        self.price(&serde_json::json!([{"DiscardMatching": x["filter"]}]))?,
                        crate::compile::index(&x["life"])?,
                    ));
                }
                ("AdditionalCost", x) => {
                    let mut p = c.additional.unwrap_or_default();
                    let (kind, x) = variant(x)?;
                    if c.or_pay.is_some() || p != Price::default() && kind.ends_with("OrPay") {
                        return Err("several additional costs".into());
                    }
                    match (kind, x) {
                        ("DiscardCard", _) => p.discard += 1,
                        ("SacrificeMatching", f) => self.sacrifice_too(&mut p, f)?,
                        ("PayXLife", _) => p.life_x = true,
                        ("ExileOrPay", x) => {
                            only(x, &["filter", "count", "mana"])?;
                            p.exile = Some(self.filter(&x["filter"])?);
                            p.exiles = crate::compile::index(&x["count"])?;
                            c.or_pay = Some(cost(&x["mana"])?);
                        }
                        ("BeholdOrPay", x) => {
                            only(x, &["filter", "mana"])?;
                            p.behold = Some(self.filter(&x["filter"])?);
                            c.or_pay = Some(cost(&x["mana"])?);
                        }
                        ("SacrificeOrPay", x) => {
                            only(x, &["filter", "mana"])?;
                            self.sacrifice_too(&mut p, &x["filter"])?;
                            c.or_pay = Some(cost(&x["mana"])?);
                        }
                        (other, _) => return Err(format!("additional cost {other}")),
                    }
                    one_pick(&p)?;
                    c.additional = Some(p);
                }
                ("CastOnly", x) => c.cast_only_if = Some(self.cond(x)?),
                ("CastFromGraveyardWithCosts", x) => c.from_graveyard_for = Some(self.price(x)?),
                ("CostsLess", x) => {
                    only(x, &["amount", "condition", "per"])?;
                    let n = crate::compile::index(&x["amount"])?;
                    less.push(match (x["condition"].is_null(), x["per"].is_null()) {
                        (true, false) => Extra::LessPer(n, self.filter(&x["per"])?),
                        (false, true) => Extra::LessIf(n, self.cond(&x["condition"])?),
                        _ => return Err("costs less".into()),
                    });
                }
                ("CostsLessMana", x) => {
                    only(x, &["mana", "times"])?;
                    let less_of = cost(&x["mana"])?;
                    if less_of.x > 0 || less_of.hybrid.1 > 0 || less_of.mono != 0 {
                        return Err("costs less mana of some kinds".into());
                    }
                    less.push(Extra::LessMana(less_of, self.num(&x["times"])?));
                }
                // Of what you control (702.41a), whether the card's filter says so or not.
                ("Affinity", f) => {
                    let what = self.filter(f)?;
                    let yours = Filter {
                        controller: Who::You,
                        ..self.filters[what as usize]
                    };
                    less.push(Extra::LessPer(1, intern(&mut self.filters, yours)));
                }
                ("CostsLessBy", n) => less.push(Extra::LessBy(self.num(n)?)),
                ("HexproofFrom", f) => {
                    only(f, &["zone", "all"])?;
                    for q in list(&f["all"]) {
                        match variant(q)? {
                            ("Color", x) => c.hexproof_from.0 |= colors(x)?,
                            ("Type", x) => c.hexproof_from.1 |= types(x)?,
                            (other, _) => return Err(format!("hexproof from {other}")),
                        }
                    }
                }
                ("ProtectionFrom", f) if *f == serde_json::json!({"zone": "Any", "all": []}) => {
                    c.rules |= rule::PROTECTED
                }
                ("Static", s) => {
                    self.a_static(s, None, c, &mut statics, &mut mods, &mut with)?;
                }
                (other, _) => return Err(format!("ability {other}")),
            }
        }
        if c.paradigm > 0 {
            self.paradigm(c)?;
        }
        if let Some((discard, life)) = or_life {
            let &[text] = &c.modes[..] else {
                return Err("costs to choose from for a spell with modes".into());
            };
            let life = Price { life, ..NO_PRICE };
            let texts = vec![text, self.again(text)];
            self.mode_prices(c, Modes::Costs, texts, vec![discard, life])?;
        }
        if let Some(x) = overload {
            let &[text] = &c.modes[..] else {
                return Err("overload for a spell with modes".into());
            };
            let mana = cost(&x["cost"])?;
            let all = &x["overloaded"];
            let ("Spell", each) = variant(&all["abilities"][0])? else {
                return Err("overloaded".into());
            };
            let mut p = NO_PRICE;
            for k in 0..6 {
                let more = mana.pips[k].checked_sub(c.cost.pips[k]);
                p.mana.pips[k] = more.ok_or("overload for less")?;
                p.mana.mask |= ((p.mana.pips[k] > 0) as u8) << k;
            }
            let more = mana.generic.checked_sub(c.cost.generic);
            p.mana.generic = more.ok_or("overload for less")?;
            p.mana.total = p.mana.generic + p.mana.pips.iter().sum::<u8>();
            if mana.x + mana.hybrid.1 + mana.mono + c.cost.hybrid.1 + c.cost.mono > 0 {
                return Err("overload for some mana".into());
            }
            let each = self.text(&each["targets"], &each["effect"], None)?;
            self.mode_prices(c, Modes::Overload, vec![text, each], vec![NO_PRICE, p])?;
        }
        let spent = |v: &Value| mentions(v, "ColorsOfManaSpentToCast");
        let of_others = |v: &Value| spent(v) && mentions(v, "SpellCast");
        c.asks_hues = (
            abilities.iter().any(|a| spent(a) && !of_others(a)),
            abilities.iter().any(of_others),
        );
        let aims = |text: &u16| !self.texts[*text as usize].targets.is_empty();
        if std::mem::take(&mut self.same_targets) && c.modes.iter().any(aims) {
            return Err("copies a spell with its targets".into());
        }
        if triggered.iter().any(|t| {
            self.texts[t.modes[0] as usize]
                .ops
                .contains(&Op::ChooseLandName)
        }) {
            c.chooses = Some(AsEnters::LandName);
        }
        if !with_flashback.is_empty() {
            c.flashback_price = Some(self.price(&Value::Array(with_flashback))?);
        }
        if c.flashback_price.is_some() && c.additional.is_some() {
            return Err("costs added to flashback's and others".into());
        }
        c.remembers_damage = self.filters[filters..]
            .iter()
            .any(|f| f.is & is::DAMAGED_BY_IT != 0 || f.controller == Who::DealtDamage);
        // Such an ability works on the stack, and any other only elsewhere.
        let casts = |t: &Triggered| match (t.when, t.or) {
            (When::Casts(_, f, None), None) => Some(self.itself(f)),
            (When::Casts(..), _) | (_, Some(When::Casts(..))) => Some(false),
            _ => None,
        };
        c.cast_trigger = triggered.iter().any(|t| casts(t) == Some(true));
        if c.cast_trigger && triggered.iter().any(|t| casts(t) == Some(false)) {
            return Err("triggers on this and other spells".into());
        }
        c.activated = activated.into();
        c.triggered = triggered.into();
        c.mana = mana.into();
        let does = |st: &Static| st.does(&self.changes, &self.cards);
        c.does = statics.iter().map(does).fold(0, |all, x| all | x);
        c.statics = statics.into();
        c.mods = mods.into();
        c.enters_with = with.into();
        c.less = less.into();
        Ok(())
    }

    /// Rule 107.4f: a way to cast it for each number of Phyrexian symbols
    /// paid with life.
    fn phyrexian(&mut self, c: &mut Card, mana: &Value) -> Res<()> {
        let of = |s: &Value| s["Phyrexian"].as_str().map(color);
        let all: Vec<u8> = list(&mana["symbols"]).filter_map(of).collect::<Res<_>>()?;
        if all.is_empty() {
            return Ok(());
        }
        let &[text] = &c.modes[..] else {
            return Err("Phyrexian mana for a spell with modes".into());
        };
        if c.is(ty::PERMANENT) {
            return Err("Phyrexian mana for a permanent".into());
        }
        let (mut texts, mut prices) = (vec![text], vec![NO_PRICE]);
        for k in 1..=all.len() {
            texts.push(self.again(text));
            let mut p = Price {
                life: 2 * k as u8,
                ..NO_PRICE
            };
            for color in &all[..k] {
                p.mana.pips[*color as usize] += 1;
                p.mana.total += 1;
            }
            prices.push(p);
        }
        self.mode_prices(c, Modes::Life, texts, prices)
    }

    /// The same text, by another number.
    fn again(&mut self, text: u16) -> u16 {
        let same = self.texts[text as usize].clone();
        self.texts.push(same);
        self.texts.len() as u16 - 1
    }

    fn mode_prices(
        &mut self,
        c: &mut Card,
        kind: Modes,
        texts: Vec<u16>,
        prices: Vec<Price>,
    ) -> Res<()> {
        let others = c.additional.is_some() || c.flashback_price.is_some();
        if !c.mode_prices.is_empty() || others || c.modes.is_empty() {
            return Err("two choices of what it costs".into());
        }
        c.modal = true;
        c.modes = texts.into();
        c.mode_prices = prices.into();
        c.mode_kind = kind;
        Ok(())
    }

    /// A card for a triggered ability that something else has trigger.
    fn by_hand(&mut self, op: Op) -> u16 {
        self.add_text(Text {
            ops: [op].into(),
            ..Text::default()
        });
        self.cards.push(Card {
            name: self.adding.clone(),
            triggered: [Triggered {
                when: When::IsDiscarded,
                or: None,
                condition: None,
                modes: [self.texts.len() as u16 - 1].into(),
                modal: false,
                sets: [].into(),
                modes_once: false,
                once_per_turn: false,
                some: false,
                optional: false,
                from_graveyard: false,
            }]
            .into(),
            ..Card::default()
        });
        self.cards.len() as u16 - 1
    }

    /// Rule 702.192a: what it does after what its text says. Each mode is a
    /// text of its own, and does so.
    fn paradigm(&mut self, c: &mut Card) -> Res<()> {
        let mut effect = Card {
            name: self.adding.clone(),
            token: true,
            effect: true,
            ..Card::default()
        };
        self.add_text(Text {
            ops: [Op::CastCopyOf].into(),
            ..Text::default()
        });
        effect.triggered = [Triggered {
            when: When::Step(Step::PrecombatMain, Who::You),
            or: None,
            condition: None,
            modes: [self.texts.len() as u16 - 1].into(),
            modal: false,
            sets: [].into(),
            modes_once: false,
            once_per_turn: false,
            some: false,
            optional: false,
            from_graveyard: false,
        }]
        .into();
        self.cards.push(effect);
        let card = self.cards.len() as u16 - 1;
        for text in &c.modes {
            let ops = &mut self.texts[*text as usize].ops;
            *ops = (ops.iter().copied())
                .chain([Op::Paradigm(c.paradigm, card)])
                .collect();
        }
        Ok(())
    }

    fn a_static(
        &mut self,
        s: &Value,
        condition: Option<Cond>,
        c: &mut Card,
        statics: &mut Vec<Static>,
        mods: &mut Vec<Mod>,
        with: &mut Vec<(Counter, Num, Option<Cond>)>,
    ) -> Res<()> {
        let (name, e) = variant(s)?;
        let nothing = Static {
            filter: 0,
            condition,
            power: Num::Fixed(0),
            toughness: Num::Fixed(0),
            change: None,
            kw: 0,
            rules: 0,
        };
        match name {
            "Conditional" => {
                only(e, &["condition", "ability"])?;
                if condition.is_some() {
                    return Err("two conditions".into());
                }
                if in_graveyard(&e["condition"]) {
                    return Err("does something from a graveyard".into());
                }
                let cond = self.cond(&e["condition"])?;
                if let Ok(("EntersTapped", t)) = variant(&e["ability"]) {
                    only(t, &["filter"])?;
                    let f = self.filter(&t["filter"])?;
                    if !self.itself(f) || c.enters_tapped_if.is_some() {
                        return Err("others enter tapped if".into());
                    }
                    c.enters_tapped_if = Some(cond);
                    return Ok(());
                }
                self.independent_cond(cond)?;
                return self.a_static(&e["ability"], Some(cond), c, statics, mods, with);
            }
            "ModifyPowerToughness" => {
                only(e, &["filter", "power", "toughness"])?;
                let (power, toughness) = (self.num(&e["power"])?, self.num(&e["toughness"])?);
                self.independent_num(power)?;
                self.independent_num(toughness)?;
                statics.push(Static {
                    filter: self.affected(&e["filter"], false)?,
                    power,
                    toughness,
                    ..nothing
                });
                return Ok(());
            }
            "CantCast" => {
                only(e, &["spells", "casters"])?;
                let f = self.filter(&e["spells"])?;
                let all = Filter {
                    zone: In::Stack,
                    ..SAME
                };
                if self.filters[f as usize] != all || e["casters"] != "Any" {
                    return Err("some can't cast spells".into());
                }
                mods.push(Mod::NoCasting(condition));
                return Ok(());
            }
            "CantBeCopied" => {
                c.rules |= rule::CANT_BE_COPIED;
                return Ok(());
            }
            "SpellsYouCastHave" if condition.is_none() => {
                only(e, &["spells", "ability"])?;
                let f = self.filter(&e["spells"])?;
                if self.filters[f as usize].zone != In::Stack {
                    return Err("spells elsewhere have".into());
                }
                mods.push(match variant(&e["ability"])? {
                    ("Affinity", of) => {
                        let of = self.filter(of)?;
                        Mod::CostsLessBy(f, Num::Count(of))
                    }
                    ("Triggered", _) => {
                        let mut holder = Card {
                            name: self.adding.clone(),
                            ..Card::default()
                        };
                        self.abilities(&mut holder, std::slice::from_ref(&e["ability"]))?;
                        if !holder.cast_trigger {
                            return Err("spells have a trigger of another kind".into());
                        }
                        self.cards.push(holder);
                        Mod::CastTrigger(f, self.cards.len() as u16 - 1)
                    }
                    ("Casualty", n) => {
                        let creature = Filter {
                            zone: In::Battlefield,
                            controller: Who::You,
                            types: ty::CREATURE,
                            power: (index(n)? as i32, SAME.power.1),
                            ..SAME
                        };
                        let copies = self.by_hand(Op::CopySpell(Num::Fixed(1)));
                        Mod::Casualty(f, intern(&mut self.filters, creature), copies)
                    }
                    (other, _) => return Err(format!("spells have {other}")),
                });
                return Ok(());
            }
            "GrantAbility"
                if e["ability"]["Miracle"]["Mana"].is_object() && condition.is_none() =>
            {
                only(e, &["filter", "ability"])?;
                let f = self.filter(&e["filter"])?;
                if self.filters[f as usize].zone != In::Hand {
                    return Err("miracle elsewhere".into());
                }
                self.prices.push(Price {
                    mana: cost(&e["ability"]["Miracle"]["Mana"])?,
                    ..NO_PRICE
                });
                let price = self.prices.len() as u16 - 1;
                let holder = self.by_hand(Op::CastFor(price));
                mods.push(Mod::Miracle(f, holder));
                return Ok(());
            }
            "GrantAbility"
                if e["ability"] == serde_json::json!({"Keyword": "SplitSecond"})
                    && condition.is_none() =>
            {
                only(e, &["filter", "ability"])?;
                let f = self.filter(&e["filter"])?;
                if self.filters[f as usize].zone != In::Stack {
                    return Err("split second elsewhere".into());
                }
                mods.push(Mod::SplitSecond(f));
                return Ok(());
            }
            "GrantAbility" => {
                only(e, &["filter", "ability"])?;
                let filter = self.affected(&e["filter"], true)?;
                let one = serde_json::json!({"Static": {"Restriction": {
                    "filter": {"zone": "Battlefield", "all": [{"Source": "Itself"}]},
                    "restriction": {"MaxAttackersEachCombat": 1}}}});
                if e["ability"] == one {
                    statics.push(Static {
                        filter,
                        rules: rule::ONE_ATTACKER,
                        ..nothing
                    });
                    return Ok(());
                }
                let (kw, holder) = self.holder(&[&e["ability"]])?;
                let change = Change {
                    holder,
                    ..Change::default()
                };
                statics.push(Static {
                    filter,
                    kw,
                    change: (holder != 0).then(|| intern(&mut self.changes, change)),
                    ..nothing
                });
                return Ok(());
            }
            "SetCharacteristics" => {
                only(e, &["filter", "changes"])?;
                let filter = self.affected(&e["filter"], true)?;
                let f = &self.filters[filter as usize];
                // What else would depend on types that others change.
                if f.types != 0 || f.subtypes != 0 {
                    return Err("changes what it asks about".into());
                }
                if !matches!(
                    condition,
                    None | Some(Cond::AtLeast(Num::Counters(One::This, _), _))
                ) {
                    return Err("changes what its condition may ask about".into());
                }
                statics.push(Static {
                    filter,
                    change: Some(self.change(&e["changes"])?),
                    ..nothing
                });
                return Ok(());
            }
            "Restriction" => {
                only(e, &["filter", "restriction"])?;
                if e["restriction"]
                    == serde_json::json!({"AbilitiesCantBeActivated": {"abilities": "Excluded", "other_costs": false}})
                    || e["restriction"]
                        == serde_json::json!({"AbilitiesCantBeActivated": {"abilities": "Excluded"}})
                {
                    let f = self.filter(&e["filter"])?;
                    let all = Filter {
                        zone: In::Any,
                        ..SAME
                    };
                    if self.filters[f as usize] == all {
                        mods.push(Mod::NoActivating(condition));
                        return Ok(());
                    }
                    if self.filters[f as usize]
                        != (Filter {
                            zone: In::Any,
                            is: is::CHOSEN_NAME,
                            ..SAME
                        })
                    {
                        return Err("whose abilities can't be activated".into());
                    }
                    statics.push(Static {
                        filter: f,
                        rules: rule::NO_ACTIVATING,
                        ..nothing
                    });
                    return Ok(());
                }
                // Rule 613.11: it applies after all that changes what they are.
                let filter = self.filter(&e["filter"])?;
                if self.filters[filter as usize].zone != In::Battlefield {
                    return Err("restricts others than permanents".into());
                }
                let (what, x) = variant(&e["restriction"])?;
                let rules = match what {
                    "CantBlock" => rule::CANT_BLOCK,
                    "CantAttackOrBlock" => rule::CANT_ATTACK | rule::CANT_BLOCK,
                    "CantBeBlocked" => rule::CANT_BE_BLOCKED,
                    "AttacksEachCombatIfAble" => rule::MUST_ATTACK,
                    "DoesntUntap" => rule::DOESNT_UNTAP,
                    "CantBeBlockedBy"
                        if self.itself(filter)
                            && condition.is_none()
                            && c.unblockable_by.is_none() =>
                    {
                        c.unblockable_by = Some(self.filter(x)?);
                        return Ok(());
                    }
                    other => return Err(format!("restriction {other}")),
                };
                if self.itself(filter) && condition.is_none() {
                    c.rules |= rules;
                } else {
                    statics.push(Static {
                        filter,
                        rules,
                        ..nothing
                    });
                }
                return Ok(());
            }
            "NotPutIntoGraveyardForZeroLoyalty" => {
                only(e, &["filter"])?;
                statics.push(Static {
                    filter: self.affected(&e["filter"], true)?,
                    rules: rule::NEEDS_NO_LOYALTY,
                    ..nothing
                });
                return Ok(());
            }
            "AnyManaForSpells" => {
                only(e, &["spells"])?;
                mods.push(Mod::AnyMana(self.filter(&e["spells"])?, condition));
                return Ok(());
            }
            "AssignCombatDamageByToughness" => {
                only(e, &["filter"])?;
                let filter = self.filter(&e["filter"])?;
                if self.filters[filter as usize].zone != In::Battlefield {
                    return Err("combat damage of others than permanents".into());
                }
                statics.push(Static {
                    filter,
                    rules: rule::BY_TOUGHNESS,
                    ..nothing
                });
                return Ok(());
            }
            "AttackAsThoughNoDefender" => {
                only(e, &["filter"])?;
                statics.push(Static {
                    filter: self.affected(&e["filter"], true)?,
                    rules: rule::IGNORES_DEFENDER,
                    ..nothing
                });
                return Ok(());
            }
            "Prevent" => {
                only(e, &["to", "from", "combat"])?;
                let (rules, f) = match (&e["to"], &e["from"], &e["combat"]) {
                    (to, Value::Null, Value::Bool(true)) => (rule::NO_COMBAT_DAMAGE_TO, to),
                    (to, Value::Null, Value::Bool(false)) => (rule::NO_OTHER_DAMAGE_TO, to),
                    (Value::Null, by, Value::Bool(true)) => (rule::NO_COMBAT_DAMAGE_BY, by),
                    _ => return Err("prevents damage".into()),
                };
                statics.push(Static {
                    filter: self.affected(f, true)?,
                    rules,
                    ..nothing
                });
                return Ok(());
            }
            _ if condition.is_some() => return Err(format!("conditional {name}")),
            "AssignsCombatDamageAsThoughPowerPositive" => c.rules |= rule::AS_POSITIVE,
            "EnteringDoesntTrigger" => {
                only(e, &["filter"])?;
                mods.push(Mod::EntersQuietly(self.filter(&e["filter"])?));
            }
            "EntersTapped" => {
                only(e, &["filter"])?;
                let f = self.filter(&e["filter"])?;
                if self.itself(f) {
                    c.enters_tapped = true;
                } else {
                    mods.push(Mod::EntersTapped(f));
                }
            }
            "BeholdOrEntersTapped" => {
                only(e, &["filter"])?;
                if c.as_enters.is_some() {
                    return Err("two choices as it enters".into());
                }
                c.as_enters = Some(AsEnters::Behold(self.filter(&e["filter"])?));
            }
            "EntersPrepared" => {
                only(e, &["filter"])?;
                let f = self.filter(&e["filter"])?;
                if !self.itself(f) {
                    return Err("others enter prepared".into());
                }
                c.enters_prepared = true;
            }
            "EntersWithCounters" => {
                only(e, &["filter", "counter", "count", "condition"])?;
                let f = self.filter(&e["filter"])?;
                let (k, n) = (self.counter(&e["counter"])?, self.num(&e["count"])?);
                let cond = self.condition(&e["condition"])?;
                if !matches!(k, Counter::P1 | Counter::Own(_) | Counter::Stun)
                    || k == Counter::Stun && !self.itself(f)
                {
                    return Err(format!("enters with counters {k:?}"));
                }
                if self.itself(f) {
                    with.push((k, n, cond));
                } else if cond.is_none() {
                    mods.push(Mod::EntersWith(f, k, n));
                } else {
                    return Err("others enter with counters".into());
                }
            }
            "AsEntersChoose" => {
                only(e, &["kind", "look_at_opponents_hand"])?;
                if c.as_enters.is_some() {
                    return Err("two choices as it enters".into());
                }
                c.as_enters = Some(match e["kind"].as_str() {
                    Some("Color") => AsEnters::Color,
                    Some("CreatureType") => {
                        // There's one to choose, whatever else is there.
                        if self.creature_types() == 0 {
                            self.subtypes(&serde_json::json!(["Shapeshifter"]))?;
                        }
                        AsEnters::CreatureType
                    }
                    Some("CardName") => AsEnters::CardName,
                    _ => return Err(format!("chooses {}", e["kind"])),
                });
            }
            "CharacteristicPowerToughness" => {
                only(e, &["power", "toughness"])?;
                let (p, t) = (self.num(&e["power"])?, self.num(&e["toughness"])?);
                self.independent_num(p)?;
                self.independent_num(t)?;
                c.sized = Some((p, t));
            }
            "Cant" => {
                let all: Vec<&Value> = list(e).collect();
                if *e
                    == serde_json::json!([{"LoseGame": {"who": "You"}}, {"WinGame": {"who": "Opponent"}}])
                {
                    mods.push(Mod::CantLose);
                    return Ok(());
                }
                for x in all {
                    match variant(x)? {
                        ("SpellCountered", x) if x["by"] == "Any" => {
                            let f = self.filter(&x["what"])?;
                            if self.itself(f) {
                                c.rules |= rule::UNCOUNTERABLE;
                            } else {
                                mods.push(Mod::Uncounterable(f));
                            }
                        }
                        ("LifeGained", x) if x["who"] == "Any" => mods.push(Mod::NoLifeGain),
                        (other, _) => return Err(format!("can't {other}")),
                    }
                }
            }
            "Replace" => {
                only(e, &["event", "instead"])?;
                let (event, x) = variant(&e["event"])?;
                let (instead, by) = variant(&e["instead"])?;
                match (event, instead) {
                    ("PutIntoGraveyard", _) => {
                        only(x, &["what"])?;
                        let f = self.filter(&x["what"])?;
                        match instead {
                            "ShuffleIntoLibrary" if self.itself(f) => {
                                c.rules |= rule::SHUFFLED_INSTEAD
                            }
                            "Exile" => mods.push(Mod::ExileInstead(f)),
                            _ => return Err(format!("instead {instead}")),
                        }
                    }
                    ("Discarded", "PutOntoBattlefield") if x["by_opponent"] == true => {
                        only(x, &["what", "by_opponent"])?;
                        let f = self.filter(&x["what"])?;
                        if !self.itself(f) {
                            return Err("others discarded".into());
                        }
                        c.rules |= rule::ENTERS_IF_DISCARDED;
                    }
                    ("TokensCreated", "CreateTokens") if x["by"] == "You" => {
                        only(x, &["by", "what"])?;
                        let f = self.filter(&x["what"])?;
                        let f = self.filters[f as usize];
                        let of_types = Filter {
                            zone: In::Any,
                            types: f.types,
                            ..SAME
                        };
                        if f != of_types {
                            return Err("some tokens instead".into());
                        }
                        let card = self.add_json(by)?;
                        mods.push(Mod::TokensInstead(f.types, card));
                    }
                    ("DamageDealt", "Double") => {
                        only(x, &["source", "opponents_only"])?;
                        mods.push(Mod::DoubleDamage {
                            by: self.filter(&x["source"])?,
                            to_opponents: x["opponents_only"] == true,
                        });
                    }
                    ("DamageDealt", "Plus") => {
                        only(x, &["source", "opponents_only", "combat"])?;
                        let Num::Fixed(n) = self.num(by)? else {
                            return Err("more damage".into());
                        };
                        mods.push(Mod::MoreDamage {
                            by: self.filter(&x["source"])?,
                            to_opponents: x["opponents_only"] == true,
                            combat: x["combat"].as_bool(),
                            n,
                        });
                    }
                    ("CountersPut", "Plus") => {
                        only(x, &["on", "counter"])?;
                        let Num::Fixed(n) = self.num(by)? else {
                            return Err("more counters".into());
                        };
                        let kind = self.counter(&x["counter"])?;
                        if kind != Counter::P1 {
                            return Err("more counters of another kind".into());
                        }
                        mods.push(Mod::MoreCounters(self.filter(&x["on"])?, kind, n));
                    }
                    ("LifeGained", "Plus") if x["who"] == "You" => {
                        let Num::Fixed(n) = self.num(by)? else {
                            return Err("more life".into());
                        };
                        mods.push(Mod::MoreLife(n));
                    }
                    ("TokensCreated", "Double") if x["by"] == "You" => {
                        only(x, &["by"])?;
                        mods.push(Mod::DoubleTokens);
                    }
                    ("CountersPut", "Double") => {
                        only(x, &["on", "by_effect"])?;
                        mods.push(Mod::DoubleCounters {
                            on: self.filter(&x["on"])?,
                            by_effect: x["by_effect"] == true,
                        });
                    }
                    _ => return Err(format!("{event}: {instead} instead")),
                }
            }
            "CostIncrease" => {
                only(e, &["spells", "amount"])?;
                mods.push(Mod::CostsMore(
                    self.filter(&e["spells"])?,
                    index(&e["amount"])?,
                ));
            }
            "CostReduction" => {
                only(e, &["spells", "amount"])?;
                let (spells, less) = (self.filter(&e["spells"])?, index(&e["amount"])?);
                // One with more {X} could then be cheaper than with less, which
                // `stage::X` doesn't look for.
                if less > 1 && self.filters[spells as usize].mana_value != SAME.mana_value {
                    return Err("{2} less by mana value".into());
                }
                mods.push(Mod::CostsLess(spells, less));
            }
            "CastAsThoughFlash" => {
                only(e, &["spells"])?;
                if e["spells"] != serde_json::json!({"zone": "Any", "all": []}) {
                    return Err("some spells as though they had flash".into());
                }
                mods.push(Mod::Flash);
            }
            "YouHave" if *e == serde_json::json!({"Keyword": "Hexproof"}) => {
                mods.push(Mod::PlayerHexproof)
            }
            "MayPlay" => {
                only(
                    e,
                    &["filter", "condition", "cast_only", "free", "once_per_type"],
                )?;
                // "Once each turn" is among its conditions there.
                let mut condition = e["condition"].clone();
                let mut once = condition == "PermissionUnusedThisTurn";
                if once {
                    condition = Value::Null;
                }
                if let Some(all) = condition.get_mut("All").and_then(|x| x.as_array_mut()) {
                    let n = all.len();
                    all.retain(|x| x != "PermissionUnusedThisTurn");
                    once |= all.len() < n;
                }
                mods.push(Mod::MayPlay {
                    what: self.filter(&e["filter"])?,
                    condition: self.condition(&condition)?,
                    cast_only: e["cast_only"] == true,
                    free: e["free"] == true,
                    once_per_type: e["once_per_type"] == true,
                    once,
                });
            }
            "NoMaximumHandSize" => mods.push(Mod::NoMaxHand),
            "AdditionalLand" => mods.push(Mod::AnotherLand),
            "GainControlOfAttached" => mods.push(Mod::ControlsHost),
            // Nobody's view of the game is kept here.
            "MayLookAtTopOfLibrary" => {}
            "MayBeginGameOnBattlefield" => {
                only(e, &[])?;
                c.begins_on_battlefield = true;
            }
            other => return Err(format!("static {other}")),
        }
        Ok(())
    }

    /// Whom a static ability affects: nothing that itself depends on such
    /// abilities (613.8), but for a keyword one that changes only power and
    /// toughness may ask about.
    fn affected(&mut self, v: &Value, keywords: bool) -> Res<F> {
        let f = self.filter(v)?;
        if self.depends(f, keywords) || self.filters[f as usize].zone != In::Battlefield {
            return Err("a static ability that depends on others".into());
        }
        Ok(f)
    }

    fn depends(&self, f: F, keywords: bool) -> bool {
        let f = &self.filters[f as usize];
        f.power != SAME.power
            || f.toughness != SAME.toughness
            || keywords && (f.kw | f.not_kw) != 0
            || (0..f.any_of.1 as u16).any(|k| self.depends(f.any_of.0 + k, keywords))
    }

    fn independent_num(&self, n: Num) -> Res<()> {
        let ok = match n {
            Num::Fixed(_)
            | Num::Counters(..)
            | Num::Life(_)
            | Num::LifeOverStart
            | Num::ThisTurn(..)
            | Num::LastTurn(..) => true,
            Num::Count(f) | Num::BasicLandTypes(f) | Num::CardTypes(f) => !self.depends(f, true),
            Num::Times(n, _) | Num::Plus(n, _) | Num::Over(n, _) => {
                return self.independent_num(self.nums[n as usize]);
            }
            _ => false,
        };
        if ok {
            Ok(())
        } else {
            Err(format!("a static amount that depends on others: {n:?}"))
        }
    }

    fn independent_cond(&self, c: Cond) -> Res<()> {
        match c {
            Cond::AtLeast(n, _) => self.independent_num(n),
            Cond::YourTurn | Cond::InCombat => Ok(()),
            Cond::Not(c) => self.independent_cond(self.conds[c as usize]),
            Cond::Both(a, b) | Cond::Either(a, b) => {
                self.independent_cond(self.conds[a as usize])?;
                self.independent_cond(self.conds[b as usize])
            }
            Cond::Matches(One::This, f) if !self.depends(f, true) => Ok(()),
            _ => Err(format!("a static condition that depends on others: {c:?}")),
        }
    }
}

/// Whether more than one of its modes may be chosen.
fn several(v: &Value) -> bool {
    v["choose"].as_u64().is_some_and(|n| n > 1)
}

/// Has the effect of a mode name its targets `by` places later.
fn later(effect: &mut Value, by: u64) -> Res<()> {
    match effect {
        Value::Array(all) => all.iter_mut().try_for_each(|x| later(x, by)),
        Value::Object(all) => all.iter_mut().try_for_each(|(k, x)| match x.as_u64() {
            Some(n) if k == "Target" || k == "TargetPlayer" => {
                *x = (n + by).into();
                Ok(())
            }
            _ if k == "ChangeTargetOfTarget" && x["target"].is_u64() => {
                x["target"] = (x["target"].as_u64().unwrap_or(0) + by).into();
                Ok(())
            }
            _ if k.contains("Target") => Err(format!("a later mode with {k}")),
            _ => later(x, by),
        }),
        Value::String(k) if k.contains("Target") => Err(format!("a later mode with {k}")),
        _ => Ok(()),
    }
}

fn spec(what: Target) -> Spec {
    Spec {
        what,
        optional: false,
        same_word: false,
        other_controller: false,
        same_zone: false,
        attached: false,
        kicked: None,
        any_number: false,
        up_to_x: false,
        divided: 0,
        per_type: false,
    }
}

fn amounts(v: &Value) -> Res<[u8; 6]> {
    let mut each = [0; 6];
    for c in list(v) {
        each[color(c.as_str().unwrap_or(""))? as usize] += 1;
    }
    Ok(each)
}

fn place(v: &Value) -> Res<Place> {
    Ok(match variant(v)? {
        ("Hand", _) => Place::Hand,
        ("Graveyard", _) => Place::Graveyard,
        ("TopOfLibrary", _) => Place::Top,
        ("Battlefield", _) => Place::Battlefield,
        ("BattlefieldTapped", _) => Place::BattlefieldTapped,
        ("Exile", _) => Place::Exile,
        ("ExileWithSource", _) => Place::Held,
        ("Stay", _) => Place::There,
        (other, _) => return Err(format!("puts it {other}")),
    })
}

fn rest(v: &Value) -> Res<Rest> {
    Ok(match variant(v)? {
        ("Stay", _) => Rest::Stay,
        ("Graveyard", _) => Rest::Graveyard,
        ("BottomOfLibraryRandomOrder", _) => Rest::Bottom,
        ("BottomOfLibraryAnyOrder", _) => Rest::BottomAsTheyLie,
        (other, _) => return Err(format!("puts the rest {other}")),
    })
}
