use crate::helpers::*;
use crate::ids::EXPLOSIVE_GETAWAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Explosive Getaway: Exile up to one target artifact or creature. Return it to the battlefield under its owner's control at the beginning of the next end step.
// Explosive Getaway deals 4 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPLOSIVE_GETAWAY, "Explosive Getaway", "{3}{R}{W}").spell(
        vec![TargetSpec::object(artifact_or_creature()).optional()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // "It" is the target, as the card it became in exile (603.7c).
            at_next_end_step(Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(4),
            },
        ]),
    )
}
