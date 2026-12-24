use crate::ids::AKROAN_LINE_BREAKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Akroan Line Breaker: Heroic — Whenever you cast a spell that targets this creature, this creature gets +2/+0 and gains intimidate until end of turn. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKROAN_LINE_BREAKER,
        "Akroan Line Breaker",
        "{2}{R}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 0),
                Effect::gain_keyword(
                    mtg_engine_core::effect::Objects::This,
                    Keyword::Intimidate,
                ),
            ]),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, this creature gets +2/+0 and gains intimidate until end of turn."),
    )
}
