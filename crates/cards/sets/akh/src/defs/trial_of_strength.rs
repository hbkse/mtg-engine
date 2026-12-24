use crate::helpers::*;
use crate::ids::TRIAL_OF_STRENGTH;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trial of Strength: When this enchantment enters, create a 4/2 green Beast creature token.
// When a Cartouche you control enters, return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRIAL_OF_STRENGTH, "Trial of Strength", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("akh", token_ids::BEAST_4_2_GREEN), 1),
            )
            .with_text("When this enchantment enters, create a 4/2 green Beast creature token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Cartouche").you_control()),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text(
                "When a Cartouche you control enters, return this enchantment to its owner's hand.",
            ),
        )
}
