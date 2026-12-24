use crate::helpers::*;
use crate::ids::WHISPERING_WIZARD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Whispering Wizard: Whenever you cast a noncreature spell, create a 1/1 white Spirit creature token with flying. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHISPERING_WIZARD,
        "Whispering Wizard",
        "{3}{U}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().not_type(CardType::Creature)),
            vec![],
            Effect::create_tokens(token("vow", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever you cast a noncreature spell, create a 1/1 white Spirit creature token with flying. This ability triggers only once each turn."),
    )
}
