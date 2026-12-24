use crate::ids::FLAYED_ONE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Flayed One: Lifelink
// Flesh Flayer — When this creature enters, mill three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLAYED_ONE, "Flayed One", "{2}{B}", &["Necron"], 4, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
            )
            .with_text("Flesh Flayer — When this creature enters, mill three cards."),
        )
}
