//! Which of the mana in a player's pool pays a cost, where the choice is
//! theirs (rules 106.4, 601.2g-h) and changes what they're left with.

use super::mana::{auto_payment, payment_mut};
use crate::action::{ApplyFlags, GameAction};
use crate::card::CardDefinition;
use crate::engine::casting::{PoolChoice, WHICH_MANA, choices_of_mana};
use crate::i18n::tr;
use crate::ids::PlayerId;
use crate::mana::{ManaType, ManaUnit};
use crate::state::GameState;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One mana in a pool, for a client to show.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ManaView {
    pub kind: ManaType,
    /// Its symbol ("{G}").
    pub symbol: String,
    /// Rule 106.6: it may be spent only on some costs.
    pub restricted: bool,
    /// Rule 106.6: something happens when it's spent on some spells.
    pub bonus: bool,
    /// What makes it differ from other mana of its type, in the words of the
    /// card that made it ("Spend this mana only to cast creature spells."),
    /// or that card's name when only what made it matters (rule 106.3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// The ways to pay a cost from the pool ([`mana_choice`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ManaChoice {
    /// "Pay {1}{R}".
    pub prompt: String,
    /// The action, its mana abilities chosen (`auto_payment`): what's sent,
    /// with one of `ways` as its payment's `pool`.
    pub action: GameAction,
    /// The mana in the pool once those are activated, in the order
    /// `Payment::pool` counts it.
    pub mana: Vec<ManaView>,
    /// For each of `mana`, the first one that's alike, itself if none before
    /// it is: whichever of those is spent, the same is left.
    pub alike: Vec<usize>,
    /// Which of `mana` may pay, each way that leaves the player with other
    /// mana, once: positions in `mana`, in order. Of mana that's alike, the
    /// first ones are named. The first way is the one `auto_payment` takes.
    pub ways: Vec<Vec<usize>>,
}

/// The mana in `player`'s pool, in its order.
pub fn mana_view(state: &GameState, player: PlayerId) -> Vec<ManaView> {
    let units = &state.player(player).mana_pool.units;
    units.iter().map(|u| view(state, u)).collect()
}

fn view(state: &GameState, unit: &ManaUnit) -> ManaView {
    ManaView {
        kind: unit.kind,
        symbol: format!("{{{}}}", unit.kind.symbol()),
        restricted: unit.restriction.is_some(),
        bonus: unit.rider.is_some(),
        text: words_of(state, unit),
    }
}

/// What makes `unit` differ from other mana of its type, in words.
fn words_of(state: &GameState, unit: &ManaUnit) -> Option<String> {
    let source = state.last_known_object(unit.source?);
    let more_to_it = unit.restriction.is_some() || unit.rider.is_some() || unit.persistent;
    if more_to_it {
        // An ability something else gave the source has its words there.
        let others = state.permanents();
        if let Some(text) = source
            .into_iter()
            .chain(others)
            .find_map(|o| said_of(&o.card, unit))
        {
            return Some(crate::i18n::card_text(&text));
        }
    }
    let by_source = more_to_it || unit.snow || state.card_table.asks_what_made_mana();
    source.filter(|_| by_source).map(|o| o.card.name.clone())
}

/// What `card` says of mana it makes that's like `unit`: the sentences about
/// "this mana" or "that mana" in the ability that makes it.
fn said_of(card: &CardDefinition, unit: &ManaUnit) -> Option<String> {
    let mut makes = vec![];
    kinds_made(&serde_json::to_value(card).ok()?, None, &mut makes);
    let this = [
        serde_json::to_value(&unit.restriction).ok()?,
        serde_json::to_value(&unit.rider).ok()?,
        unit.persistent.into(),
    ];
    // Where its words depend on the game (a chosen type), the restriction
    // on the mana isn't the one in the definition.
    let nth = makes
        .iter()
        .position(|made| made.kind == this)
        .or((makes.len() == 1).then_some(0))?;
    if let Some(said) = makes[nth].text.as_deref().and_then(about_mana) {
        return Some(said);
    }
    // A mana ability's definition has no text: it's the lines of the card's
    // that add mana, in the definition's order.
    let oracle = crate::registry::oracle_text(card.oracle_id.as_ref()?)?;
    let mut said: Vec<String> = vec![];
    for line in oracle.lines() {
        let adds = line
            .split(|c: char| !c.is_alphabetic())
            .any(|word| word.eq_ignore_ascii_case("add"));
        if let Some(about) = about_mana(line).filter(|s| adds && !said.contains(s)) {
            said.push(about);
        }
    }
    match said.len() {
        1 => said.pop(),
        n => (n == makes.len()).then(|| said.swap_remove(nth)),
    }
}

/// The sentences of `text` about the mana it makes, without the quotation
/// mark or parenthesis after the last one.
fn about_mana(text: &str) -> Option<String> {
    let about: Vec<&str> = text
        .split_inclusive(". ")
        .map(|s| s.trim().trim_end_matches(['"', ')']))
        .filter(|s| {
            let s = s.to_lowercase();
            s.contains("this mana") || s.contains("that mana")
        })
        .collect();
    (!about.is_empty()).then(|| about.join(" "))
}

/// A kind of mana a definition makes that has more to it than its type: its
/// restriction, its rider and whether it's kept, and the text of the ability
/// that makes it, if the definition has that.
#[derive(PartialEq)]
struct Made {
    kind: [Value; 3],
    text: Option<String>,
}

/// Each such kind, in the definition's order.
fn kinds_made(definition: &Value, text: Option<&str>, out: &mut Vec<Made>) {
    let text = definition.get("text").and_then(Value::as_str).or(text);
    if let Some(made) = definition.get("ProduceMana") {
        let made = Made {
            kind: ["restriction", "rider", "persistent"].map(|k| made[k].clone()),
            text: text.map(String::from),
        };
        let [restriction, rider, kept] = &made.kind;
        let plain = restriction.is_null() && rider.is_null() && *kept != true;
        if !plain && !out.contains(&made) {
            out.push(made);
        }
    }
    match definition {
        Value::Object(fields) => fields.values().for_each(|v| kinds_made(v, text, out)),
        Value::Array(items) => items.iter().for_each(|v| kinds_made(v, text, out)),
        _ => {}
    }
}

/// The most choices of mana tried for one cost.
const MOST_TRIED: usize = 20_000;

/// Rules 106.4 / 601.2g-h: the ways `action` (with a payment, everything but
/// its mana chosen) can be paid from its player's pool, the mana abilities
/// `auto_payment` picks activated first; `None` when it can't be paid, or
/// when every way leaves the same mana, so that there's nothing to choose.
pub fn mana_choice(state: &GameState, action: &GameAction) -> Option<ManaChoice> {
    let mut action = action.clone();
    payment_mut(&mut action)?.pool = None;
    let action = auto_payment(state, &action).ok()?;
    let with = |pool: &[usize]| {
        let mut a = action.clone();
        if let Some(payment) = payment_mut(&mut a) {
            payment.pool = Some(pool.to_vec());
        }
        a
    };
    let try_it = |a: GameAction| crate::apply(state, a, &ApplyFlags::NONE);
    let (_, asked) = choices_of_mana(|| try_it(with(WHICH_MANA)));
    let units = &asked.first()?.units;
    let groups = alike(state, &asked);
    let pays = asked.iter().find_map(|c| c.pays.as_ref());
    let most = match pays {
        // Rule 107.4e: at most what its symbols come to; spells that could
        // be paid for with mana of any type pay the same amount.
        Some(p) => (asked[0].cost.mana_value() + p.x * asked[0].cost.x_count()) as usize,
        None => units.len(),
    };
    let mut ways: Vec<Vec<usize>> = choices_from(&groups, most)
        .into_iter()
        .filter(|way| {
            // Known by the cost, but where the mana paid decides its X.
            let mut pays = asked
                .iter()
                .filter_map(|c| Some((c, c.pays.as_ref()?)))
                .peekable();
            match pays.peek() {
                Some(_) => pays.any(|(c, pays)| pays.with(&c.units, &c.cost, way)),
                None => !way.is_empty() && try_it(with(way)).is_ok(),
            }
        })
        .collect();
    if ways.len() < 2 {
        return None;
    }
    let first = match pays {
        Some(_) => {
            let left = asked
                .iter()
                .find_map(|c| c.pays.as_ref()?.leaving.as_ref())?;
            let taken = first_alike(&taken(units, left), &groups);
            ways.iter().position(|way| *way == taken)?
        }
        // All that may pay does.
        None => (0..ways.len()).max_by_key(|i| ways[*i].len())?,
    };
    ways[..=first].rotate_right(1);
    let cost = asked[0].cost.clone();
    let cost = pays.map_or(cost.clone(), |p| cost.with_x(p.x));
    Some(ManaChoice {
        prompt: tr!("pay-with-mana", cost = cost.to_string()),
        mana: units.iter().map(|u| view(state, u)).collect(),
        alike: (0..units.len())
            .filter_map(|i| groups.iter().find(|g| g.contains(&i)).map(|g| g[0]))
            .collect(),
        action,
        ways,
    })
}

/// The mana of a pool in groups, by position: that in one group is alike,
/// whichever of it is spent and whichever kept.
fn alike(state: &GameState, asked: &[PoolChoice]) -> Vec<Vec<usize>> {
    let by_source = state.card_table.asks_what_made_mana();
    let like = |i: usize| {
        let unit = &asked[0].units[i];
        let source = unit.source.filter(|_| by_source);
        let card = source.and_then(|id| state.last_known_object(id));
        let plain = ManaUnit {
            source: None,
            ..unit.clone()
        };
        // What it may pay for may depend on what produced it.
        let pays: Vec<_> = asked
            .iter()
            .filter_map(|c| c.pays.as_ref())
            .map(|p| (p.usable.get(i).copied(), p.as_though.get(i).copied()))
            .collect();
        (plain, card.map(|o| o.card.name.clone()), pays)
    };
    let mut groups: Vec<(_, Vec<usize>)> = vec![];
    for i in 0..asked[0].units.len() {
        let this = like(i);
        match groups.iter_mut().find(|(other, _)| *other == this) {
            Some((_, of)) => of.push(i),
            None => groups.push((this, vec![i])),
        }
    }
    groups.into_iter().map(|(_, of)| of).collect()
}

/// Each choice of how many of each group, `most` in all or fewer, naming the
/// first ones of it; up to `MOST_TRIED`.
fn choices_from(groups: &[Vec<usize>], most: usize) -> Vec<Vec<usize>> {
    let mut choices = vec![vec![]];
    for group in groups {
        let more: Vec<Vec<usize>> = choices
            .iter()
            .flat_map(|c: &Vec<usize>| {
                let room = most.saturating_sub(c.len()).min(group.len());
                (1..=room).map(move |n| [&c[..], &group[..n]].concat())
            })
            .collect();
        choices.extend(more);
        choices.truncate(MOST_TRIED);
    }
    choices.iter_mut().for_each(|c| c.sort_unstable());
    choices
}

/// The positions in `units` of those not in `left`, which are the others in
/// the same order.
fn taken(units: &[ManaUnit], left: &[ManaUnit]) -> Vec<usize> {
    let mut left = left.iter().peekable();
    (0..units.len())
        .filter(|i| left.next_if(|u| **u == units[*i]).is_none())
        .collect()
}

/// As many of each group as `way` has, the first ones of it.
fn first_alike(way: &[usize], groups: &[Vec<usize>]) -> Vec<usize> {
    let mut out: Vec<usize> = groups
        .iter()
        .flat_map(|g| &g[..g.iter().filter(|i| way.contains(i)).count()])
        .copied()
        .collect();
    out.sort_unstable();
    out
}
