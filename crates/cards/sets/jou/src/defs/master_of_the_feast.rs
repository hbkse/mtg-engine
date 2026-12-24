use crate::ids::MASTER_OF_THE_FEAST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Master of the Feast: Flying
// At the beginning of your upkeep, each opponent draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_OF_THE_FEAST,
        "Master of the Feast",
        "{1}{B}{B}",
        &["Demon"],
        5,
        5,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, each opponent draws a card."),
    )
}
