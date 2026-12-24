use crate::helpers::*;
use crate::ids::KYKAR_WINDS_FURY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Kykar, Wind's Fury: Flying
// Whenever you cast a noncreature spell, create a 1/1 white Spirit creature token with flying.
// Sacrifice a Spirit: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KYKAR_WINDS_FURY,
        "Kykar, Wind's Fury",
        "{1}{U}{R}{W}",
        &["Bird", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::create_tokens(token("m20", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("Whenever you cast a noncreature spell, create a 1/1 white Spirit creature token with flying."),
    )
    .with_ability(mana_ability(
        vec![Cost::SacrificeMatching(
            ObjectFilter::permanent().subtype("Spirit").you_control(),
        )],
        Effect::add_mana(ManaType::Red),
    ))
}
