use crate::ids::LEGION_CONQUISTADOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Legion Conquistador: When this creature enters, you may search your library for any number of cards named Legion Conquistador, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEGION_CONQUISTADOR,
        "Legion Conquistador",
        "{2}{W}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().named("Legion Conquistador"),
                u32::MAX,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for any number of cards named Legion Conquistador, reveal them, put them into your hand, then shuffle."),
    )
}
