use crate::helpers::*;
use crate::ids::IN_THE_TRENCHES;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// In the Trenches: Creatures you control get +1/+1.
// {5}{W}: Exile target nonland permanent you don't control until this enchantment leaves the battlefield. Activate only as a sorcery and only once.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IN_THE_TRENCHES, "In the Trenches", "{1}{W}{W}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                once_ever: true,
                ..ActivatedAbility::new(
                    vec![mana("{5}{W}")],
                    vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                    Effect::Exile {
                        what: Objects::Target(0),
                        until_source_leaves: true,
                    },
                )
            })
            .with_text("{5}{W}: Exile target nonland permanent you don't control until this enchantment leaves the battlefield. Activate only as a sorcery and only once."),
        )
}
