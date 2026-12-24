use crate::helpers::*;
use crate::ids::RECLAMATION_SPECIALIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::Predicate;

// Reclamation Specialist: {1}, Sacrifice an artifact creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECLAMATION_SPECIALIST,
        "Reclamation Specialist",
        "{2}{B}",
        &["Borg"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(
                    creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}, Sacrifice an artifact creature: Draw a card."),
    )
}
