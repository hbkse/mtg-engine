use crate::helpers::*;
use crate::ids::GARRUKS_UPRISING;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};

// Garruk's Uprising: When this enchantment enters, if you control a creature with power 4 or greater, draw a card. Creatures you control have trample. Whenever a creature you control with power 4 or greater enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GARRUKS_UPRISING, "Garruk's Uprising", "{2}{G}")
        .with_ability(Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control().min_power(4)),
                    what: Aggregate::Count,
                },
                n: 1,
            },
            vec![],
            Effect::draw(1),
        ).with_text("When this enchantment enters, if you control a creature with power 4 or greater, draw a card."))
        .with_ability(Ability::grant(creatures_you_control(), Trample))
        .with_ability(Ability::triggered(
            Trigger::enters(creatures_you_control().min_power(4)),
            vec![],
            Effect::draw(1),
        ).with_text("Whenever a creature you control with power 4 or greater enters, draw a card."))
}
