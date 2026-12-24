use crate::helpers::*;
use crate::ids::MECHANIZED_PRODUCTION;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mechanized Production: Enchant artifact you control
// At the beginning of your upkeep, create a token that's a copy of enchanted artifact. Then if you control eight or more artifacts with the same name as one another, you win the game.
pub fn card() -> CardDefinition {
    // Rule 201.2a: eight or more of your artifacts share a name (any name:
    // the enchanted artifact's isn't required, per its ruling).
    let eight_alike = Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            what: Aggregate::GreatestNumberSharingAName,
        },
        n: 8,
    };
    CardDefinition::aura(
        MECHANIZED_PRODUCTION,
        "Mechanized Production",
        "{2}{U}{U}",
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                token_copy(Objects::Attached, CopyExceptions::default()),
                Effect::when(eight_alike, Effect::win_the_game()),
            ]),
        )
        .with_text("At the beginning of your upkeep, create a token that's a copy of enchanted artifact. Then if you control eight or more artifacts with the same name as one another, you win the game."),
    )
}
