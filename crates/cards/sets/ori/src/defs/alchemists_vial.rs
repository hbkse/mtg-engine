use crate::helpers::*;
use crate::ids::ALCHEMISTS_VIAL;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Alchemist's Vial: When this artifact enters, draw a card.
// {1}, {T}, Sacrifice this artifact: Target creature can't attack or block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALCHEMISTS_VIAL, "Alchemist's Vial", "{2}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantAttackOrBlock),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Target creature can't attack or block this turn."),
        )
}
