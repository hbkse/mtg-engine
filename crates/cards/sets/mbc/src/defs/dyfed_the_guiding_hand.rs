use crate::helpers::*;
use crate::ids::DYFED_THE_GUIDING_HAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dyfed, the Guiding Hand: +1: Create two tapped Powerstone tokens. (They're artifacts with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// −X: Untap X target artifacts.
// −6: Search your library for an artifact card, put it onto the battlefield, then shuffle.
// Dyfed, the Guiding Hand can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(DYFED_THE_GUIDING_HAND, "Dyfed, the Guiding Hand", "{3}{U}{U}", "Dyfed", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(1, vec![], create_powerstones(2))
                .with_text("+1: Create two tapped Powerstone tokens."),
        )
        .with_ability(
            Ability::loyalty_minus_x(
                vec![TargetSpec::object(artifact()).exactly(Amount::X)],
                Effect::Untap(Objects::EachTarget),
            )
            .with_text("−X: Untap X target artifacts."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Artifact),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("−6: Search your library for an artifact card, put it onto the battlefield, then shuffle."),
        )
}
