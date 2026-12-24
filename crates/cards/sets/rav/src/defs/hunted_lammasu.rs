use crate::helpers::*;
use crate::ids::HUNTED_LAMMASU;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hunted Lammasu: Flying
// When this creature enters, target opponent creates a 4/4 black Horror creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNTED_LAMMASU,
        "Hunted Lammasu",
        "{2}{W}{W}",
        &["Lammasu"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::create_tokens_for(
                PlayerRef::Target(0),
                token("c21", token_ids::HORROR_4_4_BLACK),
                Amount::Fixed(1),
            ),
        )
        .with_text(
            "When this creature enters, target opponent creates a 4/4 black Horror creature token.",
        ),
    )
}
