use crate::helpers::*;
use crate::ids::SIMULACRUM_SYNTHESIZER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Simulacrum Synthesizer: When this artifact enters, scry 2.
// Whenever another artifact you control with mana value 3 or greater enters, create a 0/0 colorless Construct artifact creature token with "This token gets +1/+1 for each artifact you control."
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SIMULACRUM_SYNTHESIZER, "Simulacrum Synthesizer", "{2}{U}")
        .with_ability(
            Ability::when_enters(Effect::scry(2))
                .with_text("When this artifact enters, scry 2."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other()
                        .min_mana_value(3),
                ),
                vec![],
                Effect::create_tokens(token("big", token_ids::CONSTRUCT_0_0_COLORLESS), 1),
            )
            .with_text("Whenever another artifact you control with mana value 3 or greater enters, create a 0/0 colorless Construct artifact creature token with \"This token gets +1/+1 for each artifact you control.\""),
        )
}
