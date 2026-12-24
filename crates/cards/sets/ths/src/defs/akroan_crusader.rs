use crate::helpers::*;
use crate::ids::AKROAN_CRUSADER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Akroan Crusader: Heroic — Whenever you cast a spell that targets this creature, create a 1/1 red Soldier creature token with haste. (It can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AKROAN_CRUSADER, "Akroan Crusader", "{R}", &["Human", "Soldier"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
                vec![],
                Effect::create_tokens(
                    token("ths", token_ids::SOLDIER_1_1_RED).with_keywords(&[Keyword::Haste]),
                    1,
                ),
            )
            .with_text("Heroic — Whenever you cast a spell that targets this creature, create a 1/1 red Soldier creature token with haste."),
        )
}
