use crate::helpers::*;
use crate::ids::JUND_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Jund Charm: Choose one —
// • Exile target player's graveyard.
// • Jund Charm deals 2 damage to each creature.
// • Put two +1/+1 counters on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JUND_CHARM, "Jund Charm", "{B}{R}{G}").modal(vec![
        (
            vec![TargetSpec::player()],
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
            )),
        ),
        (
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(2),
            },
        ),
        (
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
        ),
    ])
}
