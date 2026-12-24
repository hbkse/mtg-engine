use crate::ids::RESOLUTE_ARCHANGEL;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Resolute Archangel: Flying
// When this creature enters, if your life total is less than your starting life total, it becomes equal to your starting life total.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESOLUTE_ARCHANGEL,
        "Resolute Archangel",
        "{5}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 603.4: an intervening "if", checked as it triggers and as it
        // resolves.
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    Box::new(Amount::StartingLife),
                ),
                n: 0,
            })),
            vec![],
            // Rule 119.5: the player gains the difference.
            Effect::SetLifeTotal {
                player: PlayerRef::Controller,
                amount: Amount::StartingLife,
            },
        )
        .with_text("When this creature enters, if your life total is less than your starting life total, it becomes equal to your starting life total."),
    )
}
