use crate::helpers::*;
use crate::ids::STRIFE_SCHOLAR_AWAKEN_THE_AGES;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Strife Scholar: Ward—Pay 2 life.
// This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Awaken the Ages: Create two 2/2 red and white Spirit creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRIFE_SCHOLAR_AWAKEN_THE_AGES,
        "Strife Scholar",
        "{2}{R}",
        &["Orc", "Sorcerer"],
        3,
        2,
    )
    .with_ability(Ability::ward("", 2))
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(STRIFE_SCHOLAR_AWAKEN_THE_AGES, "Awaken the Ages", "{5}{R}").spell(
            vec![],
            Effect::create_tokens(token("sos", token_ids::SPIRIT_2_2_WHITE_RED), 2),
        ),
    )
}
