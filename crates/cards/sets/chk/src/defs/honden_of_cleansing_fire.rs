use crate::helpers::*;
use crate::ids::HONDEN_OF_CLEANSING_FIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Honden of Cleansing Fire: At the beginning of your upkeep, you gain 2 life for each Shrine you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        HONDEN_OF_CLEANSING_FIRE,
        "Honden of Cleansing Fire",
        "{3}{W}",
    )
    .with_subtypes(&["Shrine"])
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(shrines_you_control()), 2),
            },
        )
        .with_text("At the beginning of your upkeep, you gain 2 life for each Shrine you control."),
    )
}
