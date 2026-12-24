use crate::ids::FALSE_ORDERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// False Orders: Cast this spell only during the declare blockers step.
// Remove target creature defending player controls from combat. Creatures it was blocking that had become blocked by only that creature this combat become unblocked. You may have it block an attacking creature of your choice.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FALSE_ORDERS, "False Orders", "{R}")
        .with_ability(Ability::CastOnly(Condition::DuringStep(
            Step::DeclareBlockers,
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::seq(vec![
                // Rules 506.4 / 509.1h.
                Effect::RemoveFromCombatAndUnblock(Objects::Target(0)),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::creature().attacking(),
                            1,
                        )
                        .named("chosen"),
                        Effect::BlockCreature {
                            blocker: Objects::Target(0),
                            attacker: Objects::named("chosen"),
                        },
                    ])),
                },
            ]),
        )
}
