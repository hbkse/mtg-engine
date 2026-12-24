use crate::ids::GAHIJI_HONORED_ONE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Gahiji, Honored One: Whenever a creature attacks one of your opponents or a planeswalker an opponent controls, that creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GAHIJI_HONORED_ONE, "Gahiji, Honored One", "{2}{R}{G}{W}", &["Beast"], 4, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                // A battle is neither (rule 508.1b).
                Trigger::attacks(ObjectFilter::creature().with(Predicate::AttackingPlayer {
                    player: ControllerFilter::Opponent,
                    or_planeswalker: true,
                })),
                vec![],
                Effect::pump(Objects::Triggering, 2, 0),
            )
            .with_text("Whenever a creature attacks one of your opponents or a planeswalker an opponent controls, that creature gets +2/+0 until end of turn."),
        )
}
