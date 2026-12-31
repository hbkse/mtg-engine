use crate::helpers::*;
use crate::ids::STRENGTH_FROM_THE_FALLEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Strength from the Fallen: Constellation — Whenever this enchantment or another enchantment you control enters, target creature gets +X/+X until end of turn, where X is the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        STRENGTH_FROM_THE_FALLEN,
        "Strength from the Fallen",
        "{1}{G}",
    )
    .with_ability(
        Ability::triggered(
            constellation_with_this(),
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: count(creature_card_in_your_graveyard()),
                toughness: count(creature_card_in_your_graveyard()),
            },
        )
        .with_text("Constellation — Whenever this enchantment or another enchantment you control enters, target creature gets +X/+X until end of turn, where X is the number of creature cards in your graveyard."),
    )
}
