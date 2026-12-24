use crate::helpers::*;
use crate::ids::COLLATION_TRIMATRIX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::Predicate;

// Collation Trimatrix: Tap three untapped artifact creatures you control: You draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLLATION_TRIMATRIX,
        "Collation Trimatrix",
        "{B}",
        &["Borg"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                creatures_you_control()
                    .with(Predicate::Type(vec![CardType::Artifact]))
                    .tapped(false),
                3,
            )],
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text(
            "Tap three untapped artifact creatures you control: You draw a card and lose 1 life.",
        ),
    )
}
