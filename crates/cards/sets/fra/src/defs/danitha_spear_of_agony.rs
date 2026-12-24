use crate::ids::DANITHA_SPEAR_OF_AGONY;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Danitha, Spear of Agony: First strike Whenever you cast a spell that targets an opponent or a creature an opponent controls, put a +1/+1 counter on Danitha.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DANITHA_SPEAR_OF_AGONY,
        "Danitha, Spear of Agony",
        "{2}{B}",
        &["Human", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().any_of(vec![
                ObjectFilter::spell().targeting_player(ControllerFilter::Opponent),
                ObjectFilter::spell().targeting(ObjectFilter::creature().opponent_controls()),
            ])),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you cast a spell that targets an opponent or a creature an opponent controls, put a +1/+1 counter on Danitha."),
    )
}
