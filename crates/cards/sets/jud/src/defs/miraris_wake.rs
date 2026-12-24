use crate::helpers::*;
use crate::ids::MIRARIS_WAKE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Mirari's Wake: Creatures you control get +1/+1.
// Whenever you tap a land for mana, add one mana of any type that land produced.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MIRARIS_WAKE, "Mirari's Wake", "{3}{G}{W}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
        // Rule 605.1b: a triggered mana ability.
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
}
