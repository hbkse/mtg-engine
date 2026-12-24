use crate::ids::TRIAL_OF_ZEAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trial of Zeal: When this enchantment enters, it deals 3 damage to any target.
// When a Cartouche you control enters, return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRIAL_OF_ZEAL, "Trial of Zeal", "{2}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::damage(3, 0),
            )
            .with_text("When this enchantment enters, it deals 3 damage to any target."),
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
