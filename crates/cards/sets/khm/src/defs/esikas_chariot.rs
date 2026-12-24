use crate::helpers::*;
use crate::ids::ESIKAS_CHARIOT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Esika's Chariot: When Esika's Chariot enters, create two 2/2 green Cat creature tokens.
// Whenever Esika's Chariot attacks, create a token that's a copy of target token you control.
// Crew 4
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ESIKAS_CHARIOT, "Esika's Chariot", "{3}{G}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("khm", token_ids::CAT_2_2_GREEN),
                2,
            ))
            .with_text("When Esika's Chariot enters, create two 2/2 green Cat creature tokens."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().token(true).you_control(),
                )],
                token_copy(Objects::Target(0), Default::default()),
            )
            .with_text("Whenever Esika's Chariot attacks, create a token that's a copy of target token you control."),
        )
        .with_ability(Ability::crew(4))
}
