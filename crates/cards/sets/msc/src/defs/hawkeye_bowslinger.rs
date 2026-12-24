use crate::helpers::*;
use crate::ids::HAWKEYE_BOWSLINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hawkeye, Bowslinger: Reach, vigilance
// Whenever you cast a spell that targets a creature, put a +1/+1 counter on Hawkeye. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAWKEYE_BOWSLINGER,
        "Hawkeye, Bowslinger",
        "{2}{W}",
        &["Human", "Archer", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().targeting(ObjectFilter::creature())),
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::scry(1)]),
        )
        .with_text("Whenever you cast a spell that targets a creature, put a +1/+1 counter on Hawkeye. Scry 1."),
    )
}
