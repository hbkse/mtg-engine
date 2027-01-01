//! Whether the payment the engine finds for one card leaves the mana for
//! another, on random boards of lands and what makes mana, with cards of
//! every set:
//!
//! ```text
//! cargo run --release -p mtg-engine-solver --features jemalloc --example payments -- <seconds> <seed> <folder>
//! ```
//!
//! Two cards, or a card and an ability, can each be paid for. The first is
//! cast as `cast_action` finds it. If the second can't be then, every other
//! choice of as many of the mana sources is tried for the first: one that
//! leaves the second castable is a finding.
use mtg_engine::cards;
use mtg_engine::queries;
use mtg_engine::visibility::unchecked;
use mtg_engine::*;
use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::{Duration, Instant};

const ME: PlayerId = PlayerId(0);

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
    fn of<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.below(from.len())]
    }
}

/// The second thing to pay for.
#[derive(Clone, Copy, Debug)]
enum Then {
    Cast(ObjectId),
    Activate(ObjectId, usize),
}

fn action(s: &GameState, then: Then) -> Option<GameAction> {
    match then {
        Then::Cast(id) => queries::cast_action(s, id, false, None),
        Then::Activate(id, n) => queries::activation_action(s, ME, id, n),
    }
}

fn payment(a: &mut GameAction) -> Option<&mut Payment> {
    match a {
        GameAction::CastSpell { payment, .. } => Some(payment),
        _ => None,
    }
}

/// Every way to choose `k` of `sources` (a permanent once), in the colors
/// each may make.
fn ways(sources: &[queries::ManaSourceOption], k: usize) -> Vec<Vec<ManaSource>> {
    let mut out: Vec<Vec<ManaSource>> = vec![vec![]];
    let mut done = vec![];
    for m in sources {
        let kinds: Vec<Option<ManaType>> = match m.options.is_empty() {
            true => vec![None],
            false => m.options.iter().copied().map(Some).collect(),
        };
        let mut more = vec![];
        for way in &out {
            if way.len() == k || way.iter().any(|w| w.source == m.object) {
                continue;
            }
            for kind in &kinds {
                let mut way = way.clone();
                way.push(ManaSource::new(m.object, m.ability, *kind));
                more.push(way);
            }
        }
        out.extend(more);
        if out.len() > 20_000 {
            return vec![];
        }
    }
    done.extend(out.into_iter().filter(|w| w.len() == k));
    done
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // `payments <finding.json>...`: how the engine pays for each now.
    if args[0].ends_with(".json") {
        for file in &args {
            let text = std::fs::read_to_string(file).unwrap();
            let (s, paid, other): (GameState, GameAction, GameAction) =
                serde_json::from_str(&text).unwrap();
            let first = s.player(ME).hand[0];
            let unpaid = GameAction::cast(ME, first).build();
            let sources = |a: Option<GameAction>| {
                a.and_then(|mut a| payment(&mut a).map(|p| p.mana_sources.clone()))
            };
            println!(
                "{file}\n was {:?}\n could {:?}",
                sources(Some(paid)),
                sources(Some(other))
            );
            println!(
                " cast_action {:?}",
                sources(queries::cast_action(&s, first, false, None))
            );
            println!(
                " auto_payment {:?}",
                sources(queries::auto_payment(&s, &unpaid).ok())
            );
        }
        return;
    }
    let (seconds, seed): (u64, u64) = (args[0].parse().unwrap(), args[1].parse().unwrap());
    std::fs::create_dir_all(&args[2]).unwrap();
    let all: Vec<CardDefinition> = cards::implemented()
        .into_iter()
        .filter_map(|(id, _)| cards::card(&id))
        .filter(|c| !c.is_meld_back_face())
        .collect();
    let of = |want: &dyn Fn(&CardDefinition) -> bool| -> Vec<OracleId> {
        let ids = all
            .iter()
            .filter(|c| want(c))
            .filter_map(|c| c.oracle_id.clone());
        ids.collect()
    };
    let makes_mana = |c: &CardDefinition| {
        c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
    };
    let small = |c: &CardDefinition| {
        c.mana_cost
            .as_ref()
            .is_some_and(|m| (1..=4).contains(&m.mana_value()))
    };
    let instant = |c: &CardDefinition| {
        c.types.contains(&CardType::Instant)
            || c.abilities.contains(&Ability::Keyword(Keyword::Flash))
    };
    let lands = of(&|c| c.types.contains(&CardType::Land) && makes_mana(c));
    let makers = of(&|c| {
        !c.types.contains(&CardType::Land)
            && makes_mana(c)
            && !c.subtypes.iter().any(|t| t == "Aura")
            && (c.types.contains(&CardType::Creature) || c.types.contains(&CardType::Artifact))
    });
    let spells = of(&|c| small(c));
    let instants = of(&|c| small(c) && instant(c));
    let flashback = of(&|c| {
        c.types.contains(&CardType::Instant)
            && c.abilities
                .iter()
                .any(|a| matches!(a, Ability::Flashback(_)))
    });
    let active = of(&|c| {
        (c.types.contains(&CardType::Creature) || c.types.contains(&CardType::Artifact))
            && c.abilities.iter().any(|a| {
                matches!(a, Ability::Activated(a) if !a.mana_ability && !a.sorcery_speed
                    && a.costs.iter().any(|c| matches!(c, Cost::Mana(_))))
            })
    });
    let basics = [
        cards::ids::PLAINS,
        cards::ids::ISLAND,
        cards::ids::SWAMP,
        cards::ids::MOUNTAIN,
        cards::ids::FOREST,
    ];
    eprintln!(
        "{} lands, {} others that make mana, {} spells, {} instants, {} with flashback, {} with abilities",
        lands.len(),
        makers.len(),
        spells.len(),
        instants.len(),
        flashback.len(),
        active.len()
    );
    let (mut boards, mut asked, mut both) = (0u64, 0, 0);
    let mut seen = BTreeSet::new();
    let start = Instant::now();
    std::panic::set_hook(Box::new(|_| {}));
    while start.elapsed() < Duration::from_secs(seconds) {
        let one = seed.wrapping_mul(1_000_003).wrapping_add(boards);
        boards += 1;
        let r = &mut Rng(one);
        let mut board = vec![];
        for _ in 0..2 + r.below(5) {
            board.push(match r.below(10) {
                0..=4 => r.of(&basics).clone(),
                5..=8 => r.of(&lands).clone(),
                _ => r.of(&makers).clone(),
            });
        }
        let mut sc = Scenario::new()
            .seed(one)
            .battlefield(ME, &board)
            .battlefield(
                PlayerId(1),
                &[cards::ids::GRIZZLY_BEARS, cards::ids::FOREST],
            )
            .library(ME, &basics)
            .library(PlayerId(1), &basics)
            .hand(ME, &[r.of(&spells).clone()]);
        let kind = r.below(4);
        sc = match kind {
            0 | 1 => sc.hand(ME, &[r.of(&instants).clone()]),
            2 => sc.graveyard(ME, &[r.of(&flashback).clone()]),
            _ => sc.battlefield(ME, &[r.of(&active).clone()]),
        };
        let found = catch_unwind(AssertUnwindSafe(|| {
            unchecked(|| {
                let s = sc.build();
                let first = s.player(ME).hand[0];
                let then: Vec<Then> = match kind {
                    0 | 1 => vec![Then::Cast(s.player(ME).hand[1])],
                    2 => vec![Then::Cast(s.player(ME).graveyard[0])],
                    _ => {
                        let id = s.permanents().map(|o| o.id).max().unwrap();
                        let abilities = s.ability_list(id);
                        let mana = |n: &usize| {
                            matches!(&abilities[*n], Ability::Activated(a) if !a.mana_ability
                                && a.costs.iter().any(|c| matches!(c, Cost::Mana(_))))
                        };
                        let each = (0..abilities.len()).filter(mana);
                        each.map(|n| Then::Activate(id, n)).take(1).collect()
                    }
                };
                let &then = then.first()?;
                action(&s, then)?;
                let paid = queries::cast_action(&s, first, false, None)?;
                let after = apply(&s, paid.clone(), &ApplyFlags::NONE).ok()?;
                if after.pending.is_some() || after.priority != Some(ME) {
                    return None;
                }
                if action(&after, then).is_some() {
                    return Some(None);
                }
                let k = payment(&mut paid.clone())?.mana_sources.len();
                let mut sources = queries::mana_sources(&s, ME);
                sources.retain(|m| m.costs.is_empty() && m.combination == 0);
                for way in ways(&sources, k) {
                    let mut other = paid.clone();
                    let p = payment(&mut other)?;
                    p.mana_sources = way;
                    p.additional.retain(|c| {
                        !matches!(
                            c,
                            AdditionalCost::ManaCombination { .. }
                                | AdditionalCost::TriggeredManaChoice { .. }
                        )
                    });
                    let Ok(after) = apply(&s, other.clone(), &ApplyFlags::NONE) else {
                        continue;
                    };
                    if after.pending.is_none() && action(&after, then).is_some() {
                        return Some(Some((s, paid, other, then)));
                    }
                }
                Some(None)
            })
        }));
        let Ok(Some(found)) = found else {
            continue;
        };
        asked += 1;
        let Some((s, mut paid, mut other, then)) = found else {
            both += 1;
            continue;
        };
        let name = |id: ObjectId| s.object(id).map_or("?".into(), |o| o.card.name.clone());
        let cost = |id: ObjectId| {
            let cost = s.object(id).and_then(|o| o.card.mana_cost.clone());
            cost.map_or(String::new(), |c| c.to_string())
        };
        let list = |a: &mut GameAction| {
            let sources = &payment(a).unwrap().mana_sources;
            let each = sources.iter().map(|m| match m.mana_choice {
                Some(kind) => format!("{} for {kind:?}", name(m.source)),
                None => format!("{} ({})", name(m.source), m.ability),
            });
            each.collect::<Vec<_>>().join(", ")
        };
        let first = s.player(ME).hand[0];
        let what = match then {
            Then::Cast(id) => format!("{} {}", name(id), cost(id)),
            Then::Activate(id, n) => format!("{} ability {n}", name(id)),
        };
        let board: Vec<String> = s
            .permanents()
            .filter(|o| o.controller == ME)
            .map(|o| o.card.name.to_string())
            .collect();
        let key = format!("{seed}-{boards}");
        // What sets it apart: a source that takes mana itself, mana of
        // something that isn't a land.
        let takes_mana = queries::mana_sources(&s, ME).iter().any(|m| {
            matches!(s.ability_list(m.object).get(m.ability), Some(Ability::Activated(a))
                if a.costs.iter().any(|c| matches!(c, Cost::Mana(_))))
        });
        let others = |a: &mut GameAction| {
            let sources = &payment(a).unwrap().mana_sources;
            let land = |m: &&ManaSource| {
                s.object(m.source)
                    .is_some_and(|o| o.card.types.contains(&CardType::Land))
            };
            sources.len() - sources.iter().filter(land).count()
        };
        let kind = match (takes_mana, others(&mut paid) < others(&mut other)) {
            (true, _) => "TAKES",
            (false, true) => "OTHERS",
            (false, false) => "LANDS",
        };
        println!(
            "{kind} {key} | {} {} then {what}\n    board: {}\n    paid with {}\n    could be {}",
            name(first),
            cost(first),
            board.join(", "),
            list(&mut paid),
            list(&mut other)
        );
        let file = format!("{}/{key}.json", args[2]);
        let _ = std::fs::write(file, serde_json::to_string(&(&s, &paid, &other)).unwrap());
        seen.insert(key);
    }
    println!(
        "{boards} boards, {asked} with both castable, {both} fine or not possible, {} findings",
        seen.len()
    );
}
