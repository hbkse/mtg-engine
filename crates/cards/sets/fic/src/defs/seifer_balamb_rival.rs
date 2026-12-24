use crate::ids::SEIFER_BALAMB_RIVAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Seifer, Balamb Rival: First strike
// Whenever you attack a player, goad target creature that player controls.
// Whenever a creature attacking one of your opponents becomes blocked by two or more creatures, that attacking creature gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEIFER_BALAMB_RIVAL,
        "Seifer, Balamb Rival",
        "{2}{B}{R}",
        &["Human", "Mercenary"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            // Rule 508.3e: once for each player attacked.
            Trigger::AttacksPlayer {
                attacker: Who::You,
                defender: Who::Any,
            },
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::TriggeringPlayer),
            )],
            Effect::goad(Objects::Target(0)),
        )
        .with_text("Whenever you attack a player, goad target creature that player controls."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 509.3e. Whoever controls the attacking creature.
            Trigger::On(EventFilter::new(EventKind::Blocks).with(
                EventPredicate::BecameBlockedByAtLeast(
                    ObjectFilter::creature().attacking_player(ControllerFilter::Opponent),
                    2,
                ),
            )),
            vec![],
            Effect::gain_keyword(Objects::Triggering, Keyword::Deathtouch),
        )
        .with_text("Whenever a creature attacking one of your opponents becomes blocked by two or more creatures, that attacking creature gains deathtouch until end of turn."),
    )
}
