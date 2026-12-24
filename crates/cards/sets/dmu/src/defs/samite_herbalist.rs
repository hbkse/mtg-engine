use crate::ids::SAMITE_HERBALIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Samite Herbalist: Whenever this creature becomes tapped, you gain 1 life and scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAMITE_HERBALIST,
        "Samite Herbalist",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::scry(1)]),
        )
        .with_text("Whenever this creature becomes tapped, you gain 1 life and scry 1."),
    )
}
