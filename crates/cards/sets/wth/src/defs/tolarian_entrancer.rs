use crate::ids::TOLARIAN_ENTRANCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Tolarian Entrancer: Whenever this creature becomes blocked by a creature, gain control of that creature at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOLARIAN_ENTRANCER,
        "Tolarian Entrancer",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: None,
            },
            vec![],
            Effect::delayed(
                DelayedAt::EndOfCombat,
                Effect::GainControl {
                    what: Objects::Triggering,
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            ),
        )
        .with_text("Whenever this creature becomes blocked by a creature, gain control of that creature at end of combat."),
    )
}
