use crate::ids::LAST_ONE_STANDING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Last One Standing: Choose a creature at random, then destroy the rest.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAST_ONE_STANDING, "Last One Standing", "{1}{B}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseAtRandom {
                among: Objects::Matching(ObjectFilter::creature()),
                filter: ObjectFilter::creature(),
                count: 1,
            }
            .named("chosen"),
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().other_than(Objects::named("chosen")),
            )),
        ]),
    )
}
