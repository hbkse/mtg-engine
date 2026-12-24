use crate::helpers::*;
use crate::ids::FILIGREE_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Filigree Angel: Flying
// When this creature enters, you gain 3 life for each artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FILIGREE_ANGEL,
        "Filigree Angel",
        "{5}{W}{W}{U}",
        &["Angel"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // One life-gain event of 3 per artifact.
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(
                Box::new(count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                )),
                3,
            ),
        })
        .with_text("When this creature enters, you gain 3 life for each artifact you control."),
    )
}
