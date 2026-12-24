use crate::helpers::*;
use crate::ids::SHADE_OF_TROKAIR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shade of Trokair: {W}: This creature gets +1/+1 until end of turn.
// Suspend 3—{W} (Rather than cast this card from your hand, you may pay {W} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADE_OF_TROKAIR,
        "Shade of Trokair",
        "{3}{W}",
        &["Shade"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(1, 1))
            .with_text("{W}: This creature gets +1/+1 until end of turn."),
    )
    .suspend(3, "{W}")
}
