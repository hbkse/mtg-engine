use crate::helpers::*;
use crate::ids::THOPTER_ASSEMBLY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thopter Assembly: Flying
// At the beginning of your upkeep, if you control no Thopters other than this creature, return this creature to its owner's hand and create five 1/1 colorless Thopter artifact creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOPTER_ASSEMBLY,
        "Thopter Assembly",
        "{6}",
        &["Thopter"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Not(Box::new(one_exists(
                ObjectFilter::permanent()
                    .subtype("Thopter")
                    .you_control()
                    .other(),
            ))),
            vec![],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::This),
                Effect::create_tokens(token("mbs", token_ids::THOPTER_1_1_COLORLESS), 5),
            ]),
        )
        .with_text("At the beginning of your upkeep, if you control no Thopters other than this creature, return this creature to its owner's hand and create five 1/1 colorless Thopter artifact creature tokens with flying."),
    )
}
