use crate::helpers::*;
use crate::ids::PAINWRACKER_ONI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Painwracker Oni: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// At the beginning of your upkeep, sacrifice a creature if you don't control an Ogre.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PAINWRACKER_ONI,
        "Painwracker Oni",
        "{3}{B}{B}",
        &["Demon", "Spirit"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::when(
                you_control_no("Ogre"),
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            ),
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice a creature if you don't control an Ogre.",
        ),
    )
}
