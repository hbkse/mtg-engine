use crate::helpers::*;
use crate::ids::LOXODON_SERGEANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Loxodon Sergeant: Vigilance
// When this creature enters, other creatures you control gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_SERGEANT,
        "Loxodon Sergeant",
        "{3}{W}",
        &["Elephant", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::gain_keyword(
            Objects::Matching(creatures_you_control().other()),
            Keyword::Vigilance,
        ))
        .with_text("When this creature enters, other creatures you control gain vigilance until end of turn."),
    )
}
