use crate::ids::SULTAI_EMISSARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sultai Emissary: When this creature dies, manifest the top card of your library. (Put that card onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SULTAI_EMISSARY,
        "Sultai Emissary",
        "{1}{B}",
        &["Zombie", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::manifest_top(1))
            .with_text("When this creature dies, manifest the top card of your library."),
    )
}
