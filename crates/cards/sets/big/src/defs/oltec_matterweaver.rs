use crate::helpers::*;
use crate::ids::OLTEC_MATTERWEAVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oltec Matterweaver: Whenever you cast a creature spell, choose one —
// • Create a 1/1 colorless Gnome artifact creature token.
// • Create a token that's a copy of target artifact token you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLTEC_MATTERWEAVER,
        "Oltec Matterweaver",
        "{2}{W}",
        &["Human", "Artificer"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("big", token_ids::GNOME), 1),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .token(true)
                            .you_control(),
                    )],
                    token_copy(Objects::Target(0), CopyExceptions::default()),
                ),
            ],
            false,
        )
        .with_text("Whenever you cast a creature spell, choose one —"),
    )
}
