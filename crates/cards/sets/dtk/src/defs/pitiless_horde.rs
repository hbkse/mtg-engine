use crate::helpers::*;
use crate::ids::PITILESS_HORDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Pitiless Horde: At the beginning of your upkeep, you lose 2 life.
// Dash {2}{B}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PITILESS_HORDE,
        "Pitiless Horde",
        "{2}{B}",
        &["Orc", "Berserker"],
        5,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            lose(2, PlayerRef::Controller),
        )
        .with_text("At the beginning of your upkeep, you lose 2 life."),
    )
    .dash("{2}{B}{B}")
}
