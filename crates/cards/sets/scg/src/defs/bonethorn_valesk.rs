use crate::ids::BONETHORN_VALESK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Bonethorn Valesk: Whenever a permanent is turned face up, this creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONETHORN_VALESK,
        "Bonethorn Valesk",
        "{4}{R}",
        &["Beast"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::TurnedFaceUp).object(ObjectFilter::permanent()),
            ),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text(
            "Whenever a permanent is turned face up, this creature deals 1 damage to any target.",
        ),
    )
}
