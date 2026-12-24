use crate::ids::CRUEL_WITNESS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Cruel Witness: Flying
// Whenever you cast a noncreature spell, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRUEL_WITNESS,
        "Cruel Witness",
        "{2}{U}{U}",
        &["Bird", "Horror"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().not_type(CardType::Creature)),
            vec![],
            Effect::surveil(1),
        )
        .with_text("Whenever you cast a noncreature spell, surveil 1."),
    )
}
