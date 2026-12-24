use crate::helpers::*;
use crate::ids::OB_NIXILIS_REIGNITED;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ob Nixilis Reignited: +1: You draw a card and you lose 1 life.
// −3: Destroy target creature.
// −8: Target opponent gets an emblem with "Whenever a player draws a card, you lose 2 life."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        OB_NIXILIS_REIGNITED,
        "Ob Nixilis Reignited",
        "{3}{B}{B}",
        "Nixilis",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("+1: You draw a card and you lose 1 life."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("−3: Destroy target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![TargetSpec::opponent()],
            Effect::CreateEmblem {
                player: PlayerRef::Target(0),
                abilities: vec![Ability::triggered(
                    Trigger::draws(Who::Any, None),
                    vec![],
                    lose(2, PlayerRef::Controller),
                )],
            },
        )
        .with_text("−8: Target opponent gets an emblem with \"Whenever a player draws a card, you lose 2 life.\""),
    )
}
