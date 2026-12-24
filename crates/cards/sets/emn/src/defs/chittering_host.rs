use crate::helpers::*;
use crate::ids::{CHITTERING_HOST, GRAF_RATS, MIDNIGHT_SCAVENGERS};
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Chittering Host (the combined back face of Graf Rats and Midnight Scavengers, rule 713.1):
// Haste
// Menace (This creature can't be blocked except by two or more creatures.)
// When this creature enters, other creatures you control get +1/+0 and gain menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHITTERING_HOST,
        "Chittering Host",
        "",
        &["Eldrazi", "Horror"],
        5,
        6,
    )
    .meld_back_face([GRAF_RATS, MIDNIGHT_SCAVENGERS])
    .with_keywords(&[Keyword::Haste, Keyword::Menace])
    .with_ability(
        // Rule 611.2c: the set of creatures is fixed as the ability resolves.
        Ability::when_enters(Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().other()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().other()),
                Keyword::Menace,
            ),
        ]))
        .with_text("When this creature enters, other creatures you control get +1/+0 and gain menace until end of turn."),
    )
}
