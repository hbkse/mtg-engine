use crate::helpers::*;
use crate::ids::VERDANT_HAVEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Verdant Haven: Enchant land. When this Aura enters, you gain 2 life.
// Whenever enchanted land is tapped for mana, its controller adds an
// additional one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VERDANT_HAVEN,
        "Verdant Haven",
        "{2}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(2))
            .with_text("When this Aura enters, you gain 2 life."),
    )
    .with_ability(additional_mana_of_any_color())
}
