use crate::ids::VIRUS_BEETLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Virus Beetle: When this creature enters, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VIRUS_BEETLE, "Virus Beetle", "{1}{B}", &["Insect"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Discard {
                    player: PlayerRef::EachOpponent,
                    count: Some(Amount::Fixed(1)),
                },
            )
            .with_text("When this creature enters, each opponent discards a card."),
        )
}
