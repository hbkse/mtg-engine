use crate::ids::MOLTING_SKIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Molting Skin: Return this enchantment to its owner's hand: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MOLTING_SKIN, "Molting Skin", "{2}{G}").with_ability(
        Ability::activated(
            vec![Cost::ReturnThisToHand],
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("Return this enchantment to its owner's hand: Regenerate target creature."),
    )
}
