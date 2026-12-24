//! Replicate (rule 702.56): "Replicate [cost]" means "As an additional
//! cost to cast this spell, you may pay [cost] any number of times" and
//! "When you cast this spell, if a replicate cost was paid for it, copy it
//! for each time its replicate cost was paid. If the spell has any
//! targets, you may choose new targets for any of the copies" (702.56a).
//! 702.56b: each instance is paid separately and triggers on its own
//! payments.
//!
//! How it's built, on the kicker and casualty models:
//! - the keyword is `Ability::Replicate`, its cost printed
//!   (`ReplicateCost::Mana`, or `ReplicateCost::Costs` for one that isn't
//!   mana) or "equal to its mana cost"
//!   (`ReplicateCost::ItsManaCost`, Djinn Illuminatus, granted through
//!   `StaticAbility::SpellsYouCastHave`; an {X} in it is the X chosen for
//!   the spell, 107.3a);
//! - the payment chooses it with `AdditionalCost::Replicate { instance,
//!   times }`; its mana is added to the total cost `times` times through
//!   `mechanics::optional_additional_costs` ([`add_costs`], 601.2f), and its
//!   other parts are paid with the spell's additional costs;
//! - as the spell becomes cast (`mechanics::declared_costs_cast`), each
//!   instance paid gives it "when you cast this spell, copy it N times"
//!   (601.2i), so the intervening "if" holds by construction. The copies are
//!   made even if the spell has left the stack by then (707.10, from its last
//!   known information), and aren't cast (707.10).

use crate::ability::{Ability, Cost, ReplicateCost, Trigger};
use crate::action::{AdditionalCost, Payment};
use crate::card::CardDefinition;
use crate::effect::{Effect, Objects};
use crate::error::InvalidAction;
use crate::ids::ObjectId;
use crate::mana::ManaCost;
use crate::state::GameState;

impl Ability {
    /// Replicate [cost] (rule 702.56a).
    pub fn replicate(cost: &str) -> Ability {
        Ability::Replicate(ReplicateCost::Mana(
            ManaCost::parse(cost).expect("bad replicate cost"),
        ))
    }

    /// "Replicate—Pay {E}{E}{E}" (rules 702.56a, 107.14).
    pub fn replicate_energy(energy: u32) -> Ability {
        Ability::Replicate(ReplicateCost::Costs(vec![Cost::PayEnergy(energy)]))
    }

    /// Replicate with a cost "equal to its mana cost" (rule 702.56a, Djinn
    /// Illuminatus).
    pub fn replicate_its_mana_cost() -> Ability {
        Ability::Replicate(ReplicateCost::ItsManaCost)
    }

    /// "Replicate—[costs]" (rule 702.56a: "Replicate—Tap an untapped Horror
    /// you control").
    pub fn replicate_with(costs: Vec<Cost>) -> Ability {
        Ability::Replicate(ReplicateCost::Costs(costs))
    }
}

impl ReplicateCost {
    /// The mana this replicate cost is for the card `def` (its own mana
    /// cost for `ItsManaCost`; none if it has no mana cost, or for a cost
    /// that isn't mana).
    pub fn for_card(&self, def: &CardDefinition) -> ManaCost {
        match self {
            ReplicateCost::Mana(m) => m.clone(),
            ReplicateCost::ItsManaCost => def.mana_cost.clone().unwrap_or_default(),
            ReplicateCost::Costs(costs) => ManaCost {
                symbols: costs
                    .iter()
                    .filter_map(|c| match c {
                        Cost::Mana(m) => Some(m.symbols.clone()),
                        _ => None,
                    })
                    .flatten()
                    .collect(),
            },
        }
    }

    /// Its parts that aren't mana (rule 118.8), each time it's paid.
    pub fn other_costs(&self) -> Vec<Cost> {
        match self {
            ReplicateCost::Mana(_) | ReplicateCost::ItsManaCost => vec![],
            ReplicateCost::Costs(costs) => costs
                .iter()
                .filter(|c| !matches!(c, Cost::Mana(_)))
                .cloned()
                .collect(),
        }
    }

    /// The cost in words, for the card `def`.
    pub fn words(&self, def: &CardDefinition) -> String {
        match self {
            ReplicateCost::Mana(_) | ReplicateCost::ItsManaCost => self.for_card(def).to_string(),
            // Rule 107.14: energy as its symbols.
            ReplicateCost::Costs(costs) => match costs.as_slice() {
                [Cost::PayEnergy(n)] => crate::queries::describe::energy_symbols(*n),
                costs => crate::queries::describe::costs_list(costs),
            },
        }
    }
}

/// The spell's replicate costs as cast, in order (702.56b).
pub fn instances(abilities: &[Ability]) -> Vec<&ReplicateCost> {
    abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Replicate(c) => Some(c),
            _ => None,
        })
        .collect()
}

/// How many times the payment pays each replicate instance.
pub(crate) fn declared(payment: &Payment) -> Vec<(usize, u32)> {
    payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::Replicate { instance, times } => Some((*instance, *times)),
            _ => None,
        })
        .collect()
}

/// Rules 702.56a-b / 601.2f: adds the mana of the replicate costs the
/// payment pays to `total`, each `times` times, and returns their other
/// parts, as many times (paid with the spell's other additional costs,
/// 601.2h); each instance is named at most once.
pub(crate) fn add_costs(
    def: &CardDefinition,
    abilities: &[Ability],
    payment: &Payment,
    total: &mut ManaCost,
) -> Result<Vec<Cost>, InvalidAction> {
    let costs = instances(abilities);
    let paid = declared(payment);
    let mut rest = vec![];
    let mut energy = 0u32;
    for (i, (instance, times)) in paid.iter().enumerate() {
        let Some(cost) = costs.get(*instance) else {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-no-such-replicate",
                    card = crate::i18n::Arg::name(&def.name)
                ),
            });
        };
        if paid[..i].iter().any(|(j, _)| j == instance) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-replicate-once"),
            });
        }
        let mana = cost.for_card(def);
        for _ in 0..*times {
            total.symbols.extend(mana.symbols.iter().cloned());
        }
        for other in cost.other_costs() {
            // Rule 107.14: energy paid several times is one sum.
            match other {
                Cost::PayEnergy(n) => energy = energy.saturating_add(n.saturating_mul(*times)),
                other => rest.extend(std::iter::repeat_n(other, *times as usize)),
            }
        }
    }
    if energy > 0 {
        rest.push(Cost::PayEnergy(energy));
    }
    Ok(rest)
}

/// The replicate instances the payment pays, as cast: each one's cost in
/// words (for its trigger's text) and how many times it was paid.
pub(crate) fn paid(
    s: &GameState,
    card: ObjectId,
    abilities: &[Ability],
    payment: &Payment,
) -> Vec<(String, u32)> {
    let Some(def) = s.object(card).map(|o| o.card.clone()) else {
        return vec![];
    };
    let costs = instances(abilities);
    declared(payment)
        .into_iter()
        .filter(|(_, times)| *times > 0)
        .filter_map(|(i, times)| Some((costs.get(i)?.words(&def), times)))
        .collect()
}

/// Rule 702.56a: the spell, cast with replicate costs paid, has "when you cast
/// this spell, copy it for each time its replicate cost was paid", one ability
/// for each instance paid (702.56b).
pub(crate) fn became_cast(s: &mut GameState, spell: ObjectId, paid: &[(String, u32)]) {
    for (cost, times) in paid {
        let copy = Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::copy_spell(Objects::Triggering).times(*times as i32),
        )
        .with_text(&if cost.starts_with('{') {
            format!("Replicate {cost}")
        } else {
            format!("Replicate—{cost}")
        });
        crate::engine::resolve::grant_until_end_of_turn(s, spell, copy);
    }
}
