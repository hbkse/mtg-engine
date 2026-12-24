use crate::helpers::*;
use crate::ids::KROSAN_TUSKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Krosan Tusker: Cycling {2}{G} ({2}{G}, Discard this card: Draw a card.)
// When you cycle this card, you may search your library for a basic land card, reveal that card, put it into your hand, then shuffle. (Do this before you draw.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROSAN_TUSKER,
        "Krosan Tusker",
        "{5}{G}{G}",
        &["Boar", "Beast"],
        6,
        5,
    )
    .with_ability(Ability::cycling("{2}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![],
            may(search_basic_lands(1, CardDestination::Hand)),
        )
        .with_text("When you cycle this card, you may search your library for a basic land card, reveal that card, put it into your hand, then shuffle."),
    )
}
