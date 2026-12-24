use crate::helpers::*;
use crate::ids::SKELETONIZE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skeletonize: Skeletonize deals 3 damage to target creature. When a creature dealt damage this way dies this turn, create a 1/1 black Skeleton creature token with "{B}: Regenerate this token."
pub fn card() -> CardDefinition {
    CardDefinition::instant(SKELETONIZE, "Skeletonize", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(3, 0).named("damaged"),
            // Rule 603.7b: a delayed trigger created only if the damage was
            // dealt; it lasts this turn.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().among(Objects::named("damaged")),
                },
                Effect::delayed(
                    DelayedAt::LeavesBattlefield {
                        target: Objects::Target(0),
                        to_graveyard: true,
                        to_exile: false,
                        elsewhere: false,
                    },
                    Effect::create_tokens(
                        token(
                            "ala",
                            token_ids::SKELETON_1_1_BLACK_B_REGENERATE_THIS_CREATURE,
                        ),
                        1,
                    ),
                )
                .this_turn(),
            ),
        ]),
    )
}
