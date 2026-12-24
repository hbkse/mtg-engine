use crate::ids::MINDWRACK_HARPY;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Mindwrack Harpy: Flying
// At the beginning of combat on your turn, each player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDWRACK_HARPY,
        "Mindwrack Harpy",
        "{3}{B}",
        &["Harpy"],
        3,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(3),
            },
        )
        .with_text("At the beginning of combat on your turn, each player mills three cards."),
    )
}
