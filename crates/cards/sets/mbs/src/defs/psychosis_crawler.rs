use crate::helpers::*;
use crate::ids::PSYCHOSIS_CRAWLER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Psychosis Crawler: Psychosis Crawler's power and toughness are each equal to the number of cards in your hand.
// Whenever you draw a card, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().you_own());
    CardDefinition::creature(
        PSYCHOSIS_CRAWLER,
        "Psychosis Crawler",
        "{5}",
        &["Phyrexian", "Horror"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: hand(),
            toughness: hand(),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you draw a card, each opponent loses 1 life."),
    )
}
