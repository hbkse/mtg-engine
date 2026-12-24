use crate::ids::STONESHOCK_GIANT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Stoneshock Giant: {6}{R}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
// When this creature becomes monstrous, creatures without flying your opponents control can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONESHOCK_GIANT,
        "Stoneshock Giant",
        "{3}{R}{R}",
        &["Giant"],
        5,
        4,
    )
    .with_ability(Ability::monstrosity(3, "{6}{R}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            vec![],
            // Rule 611.2c: a rules change for the turn, covering creatures that arrive later.
            Effect::GrantPlayerAbilities {
                about: None,
                player: PlayerRef::Controller,
                abilities: vec![Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature()
                        .opponent_controls()
                        .without_keyword(Keyword::Flying),
                    restriction: Restriction::CantBlock,
                })],
            },
        )
        .with_text("When this creature becomes monstrous, creatures without flying your opponents control can't block this turn."),
    )
}
