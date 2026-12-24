use crate::helpers::*;
use crate::ids::VALKO_INDORIAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Valko Indorian: Rulebreaker — A deck with this commander can have Phyrexian cards of any color identity and any basic land cards.
// Phyrexian creatures you control have menace and lifelink.
// No game here has a commander (rule 903.3), so Rulebreaker does nothing.
pub fn card() -> CardDefinition {
    let phyrexians = || creatures_you_control().subtype("Phyrexian");
    CardDefinition::creature(
        VALKO_INDORIAN,
        "Valko Indorian",
        "{3}{B}",
        &["Human", "Wizard"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::grant(phyrexians(), Keyword::Menace))
    .with_ability(Ability::grant(phyrexians(), Keyword::Lifelink))
}
