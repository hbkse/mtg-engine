use crate::helpers::*;
use crate::ids::WHIRLERMAKER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Whirlermaker: {4}, {T}: Create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WHIRLERMAKER, "Whirlermaker", "{3}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("kld", token_ids::THOPTER_1_1_COLORLESS), 1),
        )
        .with_text("{4}, {T}: Create a 1/1 colorless Thopter artifact creature token with flying."),
    )
}
