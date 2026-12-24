use crate::helpers::*;
use crate::ids::DROGSKOL_CAVALRY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Drogskol Cavalry: Flying
// Whenever another Spirit you control enters, you gain 2 life.
// {3}{W}: Create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROGSKOL_CAVALRY,
        "Drogskol Cavalry",
        "{5}{W}{W}",
        &["Spirit", "Knight"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Spirit")
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever another Spirit you control enters, you gain 2 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![],
            Effect::create_tokens(token("soi", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("{3}{W}: Create a 1/1 white Spirit creature token with flying."),
    )
}
