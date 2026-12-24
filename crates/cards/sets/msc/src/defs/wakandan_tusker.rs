use crate::ids::WAKANDAN_TUSKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Wakandan Tusker: Whenever this creature becomes tapped, you gain 1 life and scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAKANDAN_TUSKER,
        "Wakandan Tusker",
        "{1}{G/W}",
        &["Elephant"],
        2,
        3,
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
