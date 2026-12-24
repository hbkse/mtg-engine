//! Emerge (rule 702.119): "Emerge [cost]" means "You may cast this spell by
//! paying [cost] and sacrificing a creature rather than paying its mana
//! cost" and "If you chose to pay this spell's emerge cost, its total cost
//! is reduced by an amount of generic mana equal to the sacrificed
//! creature's mana value" (702.119a); "emerge from [quality]" sacrifices a
//! [quality] permanent instead (702.119b).
//!
//! - The keyword is `Ability::Emerge`, cast from wherever the card may be
//!   cast (the hand) for its cost: `AlternativeCost::Emerge`, whose cost
//!   replaces the mana cost (118.9a, extension point
//!   `mechanics::alternative_cost`, [`cost`]). A spell with several emerge
//!   abilities (its own and one granted as it's cast, "each creature spell
//!   you cast has emerge", 610.5) is cast for the one the payment names
//!   (`Payment::alternative_instance`).
//! - The permanent: named in the payment (`AdditionalCost::Emerge`) as the
//!   emerge cost is chosen (702.119c / 601.2b), exactly one, checked with
//!   the other declared costs (`mechanics::declared_costs`, [`declared`]);
//!   its mana value reduces the total cost once that is determined (601.2f /
//!   118.7a: generic mana only; extension point
//!   `mechanics::declared_cost_reductions`, [`reduce`]); it's sacrificed as
//!   the total cost is paid (702.119c / 601.2h, [`pay`]), the sacrifice
//!   recorded as paying for emerge (`GameEvent::Sacrificed::paying_for`),
//!   which "when you sacrifice this creature while casting a spell with
//!   emerge" ([`Trigger::sacrificed_to_emerge`]) looks for.

use crate::ability::{Ability, KeywordCost, Trigger, Who};
use crate::action::{AdditionalCost, AlternativeCost, Payment};
use crate::card::CardDefinition;
use crate::engine::asker::Asker;
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::state::GameState;
use crate::target::ObjectFilter;

impl Ability {
    /// Emerge [cost] (rule 702.119a): sacrificing a creature.
    pub fn emerge(cost: &str) -> Ability {
        Ability::emerge_from(ObjectFilter::creature(), cost)
    }

    /// Emerge from [quality] [cost] (rule 702.119b): sacrificing a
    /// permanent matching `sacrifice`.
    pub fn emerge_from(sacrifice: ObjectFilter, cost: &str) -> Ability {
        Ability::Emerge {
            cost: KeywordCost::Mana(ManaCost::parse(cost).expect("bad emerge cost")),
            sacrifice,
        }
    }

    /// "[Creature spells you cast have] emerge. The emerge cost is equal to
    /// its mana cost" (rules 702.119a, 118.9a; 118.6: unpayable for a spell
    /// with none).
    pub fn emerge_its_mana_cost() -> Ability {
        Ability::Emerge {
            cost: KeywordCost::ItsManaCost,
            sacrifice: ObjectFilter::creature(),
        }
    }
}

impl Trigger {
    /// "When you sacrifice this creature while casting a spell with emerge"
    /// (rules 702.119c / 603.10a): this permanent sacrificed to pay an
    /// emerge cost.
    pub fn sacrificed_to_emerge() -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::Sacrificed)
                .by(Who::You)
                .object(ObjectFilter::attached_self())
                .with(EventPredicate::AlternativeCostPaid(AlternativeCost::Emerge)),
        )
    }
}

/// The emerge abilities among `abilities` (a card's as it's cast: its own
/// first, then those granted), each with what it sacrifices; the payment
/// names one by its position (`Payment::alternative_instance`, 118.9a).
pub(crate) fn instances(abilities: &[Ability]) -> Vec<(&KeywordCost, &ObjectFilter)> {
    abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Emerge { cost, sacrifice } => Some((cost, sacrifice)),
            _ => None,
        })
        .collect()
}

/// Rules 702.119a / 118.9a / 601.2b: the emerge cost announced replaces the
/// mana cost.
pub(crate) fn cost(
    abilities: &[Ability],
    def: &CardDefinition,
    instance: Option<usize>,
) -> Result<ManaCost, InvalidAction> {
    let instances = instances(abilities);
    let (cost, _) =
        instances
            .get(instance.unwrap_or(0))
            .ok_or_else(|| InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-no-emerge"),
            })?;
    // Rule 118.6: "equal to its mana cost" with no mana cost can't be paid.
    cost.for_card(def)
        .ok_or_else(|| InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!(
                "errors-no-mana-cost",
                card = crate::i18n::Arg::name(&def.name)
            ),
        })
}

/// Rules 702.119a-b / 101.2: whether `player` may sacrifice `id` for the
/// emerge cost at `instance` of a spell with these abilities: a permanent
/// they control matching what that emerge ability sacrifices, that can be
/// sacrificed.
fn can_sacrifice_for_emerge(
    s: &GameState,
    player: PlayerId,
    abilities: &[Ability],
    instance: usize,
    id: ObjectId,
) -> bool {
    let instances = instances(abilities);
    let Some((_, filter)) = instances.get(instance) else {
        return false;
    };
    s.object(id)
        .is_some_and(|o| o.is_on_battlefield() && o.controller == player)
        && crate::engine::targets::object_matches(s, filter, id, Asker::new(player, None))
        && !s.cant_be_sacrificed(id)
}

/// For clients: the permanents `player` could sacrifice for the emerge cost
/// at `instance` of a spell with these abilities.
pub(crate) fn sacrifice_candidates(
    s: &GameState,
    player: PlayerId,
    abilities: &[Ability],
    instance: usize,
) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| can_sacrifice_for_emerge(s, player, abilities, instance, *id))
        .collect()
}

/// Rules 702.119a-c / 601.2b: the permanent the payment names to sacrifice
/// for the emerge cost, checked: exactly one with the emerge cost, none
/// without it.
pub(crate) fn declared(
    s: &GameState,
    player: PlayerId,
    abilities: &[Ability],
    payment: &Payment,
) -> Result<Option<ObjectId>, InvalidAction> {
    let named: Vec<ObjectId> = payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::Emerge(id) => Some(*id),
            _ => None,
        })
        .collect();
    let emerging = payment.alternative == Some(AlternativeCost::Emerge);
    let instance = payment.alternative_instance.unwrap_or(0);
    let bad = |reason: crate::i18n::Message| Err(InvalidAction::CannotPayCost { reason });
    match named.as_slice() {
        [] if !emerging => Ok(None),
        _ if !emerging => bad(crate::i18n::msg!("errors-emerge-not-paid")),
        [id] if can_sacrifice_for_emerge(s, player, abilities, instance, *id) => Ok(Some(*id)),
        [_] => bad(crate::i18n::msg!("errors-emerge-sacrifice")),
        _ => bad(crate::i18n::msg!("errors-emerge-one")),
    }
}

/// Rules 702.119a / 601.2f / 118.7a: the total cost reduced by generic mana
/// equal to the sacrificed permanent's mana value, judged as the total cost
/// is determined (before anything is paid); an X in it counts as the
/// generic mana it was chosen to be (107.3).
pub(crate) fn reduce(
    s: &GameState,
    sacrificed: Option<ObjectId>,
    cost: ManaCost,
    x: u32,
) -> ManaCost {
    let value = sacrificed
        .and_then(|id| s.characteristics(id))
        .map_or(0, |c| c.mana_value());
    if value == 0 {
        return cost;
    }
    let mut cost = cost;
    crate::engine::casting::reduce_generic_with_x(&mut cost, value, x);
    cost
}

/// Rules 702.119c / 601.2h: sacrifices the permanent as the total cost is
/// paid, recorded as paying for emerge.
pub(crate) fn pay(s: &mut GameState, sacrificed: Option<ObjectId>) -> Option<ObjectId> {
    crate::engine::zones::sacrifice_paying(s, sacrificed?, Some(AlternativeCost::Emerge))
}
