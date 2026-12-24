use crate::helpers::*;
use crate::ids::DRANNITH_HEALER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Drannith Healer: Whenever you cycle another card, you gain 1 life.
// Cycling {1}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRANNITH_HEALER,
        "Drannith Healer",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(you_cycle(), vec![], Effect::gain_life(1))
            .with_text("Whenever you cycle another card, you gain 1 life."),
    )
    .with_ability(Ability::cycling("{1}"))
}
