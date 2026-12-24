use crate::helpers::*;
use crate::ids::KELDON_MEGALITHS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Keldon Megaliths: This land enters tapped.
// {T}: Add {R}.
// Hellbent — {1}{R}, {T}: This land deals 1 damage to any target. Activate only if you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(KELDON_MEGALITHS, "Keldon Megaliths")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(hellbent()),
                ..ActivatedAbility::new(
                    vec![mana("{1}{R}"), Cost::Tap],
                    vec![TargetSpec::any_target()],
                    Effect::damage(1, 0),
                )
            })
            .with_text("Hellbent — {1}{R}, {T}: This land deals 1 damage to any target. Activate only if you have no cards in hand."),
        )
}
