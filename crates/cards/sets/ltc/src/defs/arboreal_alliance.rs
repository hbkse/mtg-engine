use crate::helpers::*;
use crate::ids::ARBOREAL_ALLIANCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Arboreal Alliance: When this enchantment enters, create an X/X green Treefolk creature token.
// Whenever you attack with one or more Elves, populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARBOREAL_ALLIANCE, "Arboreal Alliance", "{X}{G}{G}")
        .with_ability(
            Ability::when_enters(Effect::sized_tokens(
                token("ltc", token_ids::TREEFOLK_X_X_GREEN),
                Amount::Fixed(1),
                // Rule 107.3m: the X of the spell it was; 0 if it wasn't one.
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ValueOfX,
                },
            ))
            .with_text(
                "When this enchantment enters, create an X/X green Treefolk creature token.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attack_with(Who::You, ObjectFilter::permanent().subtype("Elf"), 1),
                vec![],
                Effect::populate(),
            )
            .with_text("Whenever you attack with one or more Elves, populate."),
        )
}
