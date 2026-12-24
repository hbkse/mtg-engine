use crate::helpers::*;
use crate::ids::HAPATRA_THE_DESERT_FROST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hapatra, the Desert Frost: When Hapatra enters, for each opponent, tap up to one target creature that player controls. Put a stun counter on each of those creatures. (If a permanent with a stun counter would become untapped, remove one from it instead.) {2}{U}: Untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAPATRA_THE_DESERT_FROST,
        "Hapatra, the Desert Frost",
        "{3}{U}",
        &["Human", "Wizard"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        // Two players: up to one creature of the one opponent.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls().optional()],
            tap_and_stun(Objects::EachTarget),
        )
        .with_text("When Hapatra enters, for each opponent, tap up to one target creature that player controls. Put a stun counter on each of those creatures."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::creature()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{2}{U}: Untap target creature."),
    )
}
