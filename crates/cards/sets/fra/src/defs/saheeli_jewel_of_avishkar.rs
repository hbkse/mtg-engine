use crate::helpers::*;
use crate::ids::SAHEELI_JEWEL_OF_AVISHKAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Saheeli, Jewel of Avishkar: Thopters you control have haste. Whenever you cast a noncreature spell, create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAHEELI_JEWEL_OF_AVISHKAR,
        "Saheeli, Jewel of Avishkar",
        "{2}{U}{R}",
        &["Human", "Artificer"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Thopter").you_control(),
        Haste,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().not_type(CardType::Creature)),
            vec![],
            Effect::create_tokens(token("fra", token_ids::THOPTER_1_1_COLORLESS), 1),
        )
        .with_text("Whenever you cast a noncreature spell, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
}
