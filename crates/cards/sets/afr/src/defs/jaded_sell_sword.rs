use crate::ids::JADED_SELL_SWORD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Jaded Sell-Sword: When this creature enters, if mana from a Treasure was spent to cast it, it gains first strike and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JADED_SELL_SWORD, "Jaded Sell-Sword", "{3}{R}", &["Dragon", "Warrior"], 4, 3).with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::ManaFromSourcesSpentToCast(
                    ObjectFilter::permanent().subtype("Treasure"),
                ),
            },
            n: 1,
        },
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
                Effect::gain_keyword(Objects::This, Keyword::Haste),
            ]),
        )
        .with_text("When this creature enters, if mana from a Treasure was spent to cast it, it gains first strike and haste until end of turn."),
    )
}
