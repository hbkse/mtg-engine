use crate::helpers::*;
use crate::ids::AURA_OF_DOMINION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Aura of Dominion: Enchant creature
// {1}, Tap an untapped creature you control: Untap enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        AURA_OF_DOMINION,
        "Aura of Dominion",
        "{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::tap_matching(creatures_you_control().tapped(false), 1),
            ],
            vec![],
            Effect::Untap(Objects::Attached),
        )
        .with_text("{1}, Tap an untapped creature you control: Untap enchanted creature."),
    )
}
