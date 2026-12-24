use crate::helpers::*;
use crate::ids::BONDS_OF_MORTALITY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Bonds of Mortality: When this enchantment enters, draw a card.
// {G}: Creatures your opponents control lose hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BONDS_OF_MORTALITY, "Bonds of Mortality", "{1}{G}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this enchantment enters, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{G}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::Matching(opponents_creatures()),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Hexproof, Keyword::Indestructible],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{G}: Creatures your opponents control lose hexproof and indestructible until end of turn."),
        )
}
