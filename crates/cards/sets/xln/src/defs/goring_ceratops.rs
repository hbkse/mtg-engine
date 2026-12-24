use crate::helpers::*;
use crate::ids::GORING_CERATOPS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Goring Ceratops: Double strike
// Whenever this creature attacks, other creatures you control gain double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORING_CERATOPS,
        "Goring Ceratops",
        "{5}{W}{W}",
        &["Dinosaur"],
        3,
        3,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::when_attacks(Effect::gain_keyword(
            Objects::Matching(creatures_you_control().other()),
            Keyword::DoubleStrike,
        ))
        .with_text("Whenever this creature attacks, other creatures you control gain double strike until end of turn."),
    )
}
