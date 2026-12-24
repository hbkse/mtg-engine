use crate::helpers::*;
use crate::ids::VANGUARD_OF_BRIMAZ;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Vanguard of Brimaz: Vigilance
// Heroic — Whenever you cast a spell that targets this creature, create a 1/1 white Cat Soldier creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VANGUARD_OF_BRIMAZ,
        "Vanguard of Brimaz",
        "{W}{W}",
        &["Cat", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::create_tokens(token("bng", token_ids::CAT_SOLDIER), 1),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, create a 1/1 white Cat Soldier creature token with vigilance."),
    )
}
