use crate::ids::METROPOLIS_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Metropolis Angel: Flying
// Whenever you attack with one or more creatures with counters on them, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METROPOLIS_ANGEL,
        "Metropolis Angel",
        "{2}{W}{U}",
        &["Angel", "Soldier"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(Who::You, ObjectFilter::creature().with_any_counter(), 1),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever you attack with one or more creatures with counters on them, draw a card.",
        ),
    )
}
