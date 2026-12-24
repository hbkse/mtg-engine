use crate::ids::ZENDIKAR_RESURGENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Zendikar Resurgent: Whenever you tap a land for mana, add one mana of any type that land produced. (The types of mana are white, blue, black, red, green, and colorless.)
// Whenever you cast a creature spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ZENDIKAR_RESURGENT, "Zendikar Resurgent", "{5}{G}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::TappedForMana(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                vec![],
                Effect::produce(ManaProduce::OneOfTypesProduced),
            )
            .with_text(
                "Whenever you tap a land for mana, add one mana of any type that land produced.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you cast a creature spell, draw a card."),
        )
}
