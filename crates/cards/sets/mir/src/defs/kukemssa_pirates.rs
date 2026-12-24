use crate::ids::KUKEMSSA_PIRATES;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Kukemssa Pirates: Whenever this creature attacks and isn't blocked, you may gain control of target artifact defending player controls. If you do, this creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUKEMSSA_PIRATES,
        "Kukemssa Pirates",
        "{3}{U}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: false,
                    },
                    Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage),
                ])),
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may gain control of target artifact defending player controls. If you do, this creature assigns no combat damage this turn."),
    )
}
