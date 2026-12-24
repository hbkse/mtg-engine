use crate::helpers::*;
use crate::ids::TOKKA_RAHZAR_TERRIBLE_TWOS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Tokka & Rahzar, Terrible Twos: This spell can't be countered.
// Menace
// Whenever a player casts a spell, if the amount of mana spent to cast it was less than its mana value, Tokka & Rahzar deal 3 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOKKA_RAHZAR_TERRIBLE_TWOS,
        "Tokka & Rahzar, Terrible Twos",
        "{B/R}{B/R}",
        &["Turtle", "Wolf", "Mutant"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    }),
                    Box::new(mana_spent_on(Objects::Triggering)),
                ),
                n: 1,
            },
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("Whenever a player casts a spell, if the amount of mana spent to cast it was less than its mana value, Tokka & Rahzar deal 3 damage to that player."),
    )
}
