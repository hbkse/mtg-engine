use crate::helpers::*;
use crate::ids::SOPHINA_SPEARSAGE_DESERTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sophina, Spearsage Deserter: Menace
// Whenever Sophina, Spearsage Deserter attacks, investigate once for each nontoken attacking creature. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this artifact: Draw a card.")
// Partner—Friends forever (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOPHINA_SPEARSAGE_DESERTER,
        "Sophina, Spearsage Deserter",
        "{2}{R}{W}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace, Keyword::Partner])
    .with_ability(
        Ability::when_attacks(Effect::investigate_by(
            PlayerRef::Controller,
            count(ObjectFilter::creature().attacking().token(false)),
        ))
        .with_text(
            "Whenever Sophina, Spearsage Deserter attacks, investigate once for each nontoken attacking creature.",
        ),
    )
}
