use crate::helpers::*;
use crate::ids::GEMPALM_AVENGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gempalm Avenger: Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)
// When you cycle this card, Soldier creatures get +1/+1 and gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEMPALM_AVENGER,
        "Gempalm Avenger",
        "{5}{W}",
        &["Human", "Soldier"],
        3,
        5,
    )
    .with_ability(Ability::cycling("{2}{W}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![],
            pump_and_grant(
                Objects::Matching(creatures_of_type("Soldier")),
                1,
                1,
                Keyword::FirstStrike,
            ),
        )
        .with_text("When you cycle this card, Soldier creatures get +1/+1 and gain first strike until end of turn."),
    )
}
