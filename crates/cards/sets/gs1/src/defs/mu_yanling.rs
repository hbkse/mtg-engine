use crate::helpers::*;
use crate::ids::MU_YANLING;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mu Yanling: +2: Target creature can't be blocked this turn.
// −3: Draw two cards.
// −10: Tap all creatures your opponents control. You take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(MU_YANLING, "Mu Yanling", "{4}{U}{U}", "Yanling", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(
                2,
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("+2: Target creature can't be blocked this turn."),
        )
        .with_ability(
            Ability::loyalty(-3, vec![], Effect::draw(2)).with_text("−3: Draw two cards."),
        )
        .with_ability(
            Ability::loyalty(
                -10,
                vec![],
                Effect::seq(vec![
                    Effect::Tap(Objects::Matching(opponents_creatures())),
                    Effect::ExtraTurn {
                        player: PlayerRef::Controller,
                        rules: vec![],
                    },
                ]),
            )
            .with_text("−10: Tap all creatures your opponents control. You take an extra turn after this one."),
        )
}
