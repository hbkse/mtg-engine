use crate::helpers::lose;
use crate::ids::HIRED_HEXBLADE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Hired Hexblade: When this creature enters, if mana from a Treasure was spent to cast it, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HIRED_HEXBLADE, "Hired Hexblade", "{1}{B}", &["Elf", "Warlock"], 2, 2).with_ability(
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
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("When this creature enters, if mana from a Treasure was spent to cast it, you draw a card and you lose 1 life."),
    )
}
