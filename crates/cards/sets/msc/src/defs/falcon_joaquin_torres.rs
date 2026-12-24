use crate::helpers::*;
use crate::ids::FALCON_JOAQUIN_TORRES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Falcon, Joaquin Torres: Flying, lifelink
// Battalion — Whenever Falcon and at least two other creatures attack, put a +1/+1 counter on him and scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALCON_JOAQUIN_TORRES,
        "Falcon, Joaquin Torres",
        "{2}{W}",
        &["Bird", "Human", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            battalion(),
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::scry(1)]),
        )
        .with_text("Battalion — Whenever Falcon and at least two other creatures attack, put a +1/+1 counter on him and scry 1."),
    )
}
