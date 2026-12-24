use crate::helpers::*;
use crate::ids::COLLEEN_WING_STREET_SAMURAI;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Colleen Wing, Street Samurai: Whenever you cast a spell that targets a creature you control, put a +1/+1 counter on Colleen Wing. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLLEEN_WING_STREET_SAMURAI,
        "Colleen Wing, Street Samurai",
        "{1}{W}",
        &["Human", "Samurai", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().targeting(creatures_you_control())),
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::scry(1)]),
        )
        .with_text("Whenever you cast a spell that targets a creature you control, put a +1/+1 counter on Colleen Wing. Scry 1."),
    )
}
