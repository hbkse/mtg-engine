//! Freerunning (rule 702.173): a static ability that functions on the
//! stack, "You may pay [cost] rather than pay this spell's mana cost if a
//! player was dealt combat damage this turn by a creature that, at the time
//! it dealt that damage, was an Assassin creature or a commander under your
//! control" (702.173a).
//!
//! - The keyword is `Ability::Freerunning`; its cost may have parts that
//!   aren't mana ("Freerunning—Return a blue creature you control to its
//!   owner's hand"), paid like any additional cost's.
//! - The alternative cost (118.9), chosen with `AlternativeCost::Freerunning`:
//!   extension point `mechanics::alternative_cost` ([`cost`]). It never
//!   changes when the spell may be cast (118.9a).
//! - The condition is prowl's shape (`mechanics::prowl`): this turn's combat
//!   `DamageDealt` events, their source judged as it dealt the damage
//!   (603.10a). No card is a commander in the games played here
//!   (`Predicate::Commander`), so in fact only an Assassin allows it.
//! - "[Spells] you cast have freerunning [cost]" is
//!   `StaticAbility::SpellsYouCastHave` (610.5). A spell with several
//!   freerunning abilities is cast for one of them, named by the payment's
//!   `alternative_instance` (118.9a).
//! - "If this spell's freerunning cost was paid" is
//!   `Condition::freerunning_cost_paid()`; "has freerunning" is
//!   `KeywordAbility::Freerunning`.

use crate::ability::{Ability, Cost, Who};
use crate::action::AlternativeCost;
use crate::card::CardType;
use crate::effect::Condition;
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventPredicate};
use crate::i18n::tr;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::state::GameState;
use crate::target::{FilterZone, ObjectFilter, Predicate};

impl Ability {
    /// "Freerunning [cost]" (rule 702.173a).
    pub fn freerunning(cost: &str) -> Ability {
        Ability::freerunning_with(cost, vec![])
    }

    /// "Freerunning—[mana], [other costs]" (rule 702.173a); no mana is "".
    pub fn freerunning_with(cost: &str, additional: Vec<Cost>) -> Ability {
        Ability::Freerunning {
            cost: ManaCost::parse(cost).expect("bad freerunning cost"),
            additional,
        }
    }
}

impl Condition {
    /// Rule 702.173a: "a player was dealt combat damage this turn by a
    /// creature that, at the time it dealt that damage, was an Assassin
    /// creature or a commander under your control".
    pub fn freerunning() -> Condition {
        Condition::happened_this_turn(
            EventFilter::player_dealt_damage(Who::Any, Some(true))
                .with(EventPredicate::SourceControlledThen(Who::You))
                .source(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .with(Predicate::Type(vec![CardType::Creature]))
                        .with(Predicate::AnyOf(vec![
                            ObjectFilter::in_zone(FilterZone::Any).subtype("Assassin"),
                            ObjectFilter::in_zone(FilterZone::Any).commander(),
                        ])),
                ),
        )
    }

    /// "If this spell's freerunning cost was paid" (rule 702.173a).
    pub fn freerunning_cost_paid() -> Condition {
        Condition::AlternativeCostPaid(AlternativeCost::Freerunning)
    }
}

/// The freerunning abilities among `abilities`, in order (rule 118.9a: the
/// payment's `alternative_instance` counts them).
pub(crate) fn instances(abilities: &[Ability]) -> Vec<(&ManaCost, &Vec<Cost>)> {
    abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Freerunning { cost, additional } => Some((cost, additional)),
            _ => None,
        })
        .collect()
}

/// Rule 702.173a: whether `player` may cast `card`, which has `abilities` as
/// it's cast, for a freerunning cost now.
pub(crate) fn available(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    abilities: &[Ability],
) -> bool {
    let condition = Condition::freerunning();
    !instances(abilities).is_empty()
        && crate::engine::resolve::condition_holds(s, &condition, player, Some(card), false)
}

/// Rule 702.173a: the freerunning cost (the `instance`-th) replaces the mana
/// cost (118.9a), with its parts that aren't mana; `abilities` are the
/// spell's as it's cast (610.5: a granted freerunning counts).
pub(crate) fn cost(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    abilities: &[Ability],
    instance: Option<usize>,
) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    let found = instances(abilities)
        .get(instance.unwrap_or(0))
        .map(|(mana, other)| ((*mana).clone(), (*other).clone()));
    let Some(cost) = found else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-freerunning"),
        });
    };
    if !available(s, player, card, abilities) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-freerunning-condition"),
        });
    }
    Ok(cost)
}

/// "Freerunning {1}{B}", "Freerunning—[costs]".
pub(crate) fn describe(cost: &ManaCost, additional: &[Cost]) -> String {
    if additional.is_empty() {
        return tr!("ability-freerunning", cost = cost.to_string());
    }
    let mana = (!cost.symbols.is_empty()).then(|| Cost::Mana(cost.clone()));
    let costs: Vec<Cost> = mana.into_iter().chain(additional.iter().cloned()).collect();
    tr!(
        "ability-freerunning-with",
        costs = crate::queries::describe::costs_list(&costs)
    )
}
