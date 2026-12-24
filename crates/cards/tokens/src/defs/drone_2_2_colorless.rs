use crate::helpers::lose;
use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

/// A 2/2 colorless Drone artifact creature token with deathtouch and "When
/// this creature leaves the battlefield, each opponent loses 2 life and you
/// gain 2 life."
pub fn token() -> CardDefinition {
    creature("Drone", &[], &["Drone"], 2, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::attached_self()),
                vec![],
                Effect::seq(vec![lose(2, PlayerRef::EachOpponent), Effect::gain_life(2)]),
            )
            .with_text(
                "When this creature leaves the battlefield, each opponent loses 2 life and you gain 2 life.",
            ),
        )
}
