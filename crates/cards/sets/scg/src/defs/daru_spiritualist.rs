use crate::helpers::*;
use crate::ids::DARU_SPIRITUALIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Daru Spiritualist: Whenever a Cleric creature you control becomes the target of a spell or ability, it gets +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARU_SPIRITUALIST,
        "Daru Spiritualist",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(creatures_of_type("Cleric").you_control())
                    .by(Who::Any),
            ),
            vec![],
            Effect::pump(Objects::TriggeringOther, 0, 2),
        )
        .with_text("Whenever a Cleric creature you control becomes the target of a spell or ability, it gets +0/+2 until end of turn."),
    )
}
