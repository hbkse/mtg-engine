use crate::helpers::*;
use crate::ids::SHALESKIN_BRUISER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Shaleskin Bruiser: Trample
// Whenever this creature attacks, it gets +3/+0 until end of turn for each other attacking Beast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHALESKIN_BRUISER,
        "Shaleskin Bruiser",
        "{6}{R}",
        &["Beast"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            pump_by(
                Objects::This,
                Amount::Scaled(Box::new(count(of_type("Beast").attacking().other())), 3),
                Amount::Fixed(0),
            ),
        )
        .with_text("Whenever this creature attacks, it gets +3/+0 until end of turn for each other attacking Beast."),
    )
}
