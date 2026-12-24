use crate::helpers::*;
use crate::ids::BOLA_WARRIOR;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bola Warrior: {R}, {T}, Discard a card: Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOLA_WARRIOR,
        "Bola Warrior",
        "{1}{R}",
        &["Human", "Spellshaper", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{R}, {T}, Discard a card: Target creature can't block this turn."),
    )
}
