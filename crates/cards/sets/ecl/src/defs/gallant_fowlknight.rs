use crate::helpers::*;
use crate::ids::GALLANT_FOWLKNIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Gallant Fowlknight: When this creature enters, creatures you control get +1/+0 until end of turn. Kithkin creatures you control also gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALLANT_FOWLKNIGHT,
        "Gallant Fowlknight",
        "{3}{W}",
        &["Kithkin", "Knight"],
        3,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            pump_team(1, 0),
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().subtype("Kithkin")),
                Keyword::FirstStrike,
            ),
        ]))
        .with_text("When this creature enters, creatures you control get +1/+0 until end of turn. Kithkin creatures you control also gain first strike until end of turn."),
    )
}
