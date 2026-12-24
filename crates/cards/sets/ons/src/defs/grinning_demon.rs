use crate::helpers::*;
use crate::ids::GRINNING_DEMON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Grinning Demon: At the beginning of your upkeep, you lose 2 life.
// Morph {2}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRINNING_DEMON,
        "Grinning Demon",
        "{2}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            lose(2, PlayerRef::Controller),
        )
        .with_text("At the beginning of your upkeep, you lose 2 life."),
    )
    .with_ability(Ability::morph("{2}{B}{B}"))
}
