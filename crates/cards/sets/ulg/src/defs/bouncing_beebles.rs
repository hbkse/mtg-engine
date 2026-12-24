use crate::helpers::*;
use crate::ids::BOUNCING_BEEBLES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Bouncing Beebles: This creature can't be blocked as long as defending player controls an artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOUNCING_BEEBLES,
        "Bouncing Beebles",
        "{2}{U}",
        &["Beeble"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        one_exists(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .controlled_by(ControllerFilter::DefendingPlayer),
        ),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
