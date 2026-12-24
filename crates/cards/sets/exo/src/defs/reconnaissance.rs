use crate::helpers::*;
use crate::ids::RECONNAISSANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Reconnaissance: {0}: Remove target attacking creature you control from combat and untap it. (If you activate during end of combat, the creature will untap after it deals combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RECONNAISSANCE, "Reconnaissance", "{W}").with_ability(
        Ability::activated(
            vec![mana("{0}")],
            vec![TargetSpec::object(creatures_you_control().attacking())],
            Effect::seq(vec![
                Effect::RemoveFromCombat(Objects::Target(0)),
                Effect::Untap(Objects::Target(0)),
            ]),
        )
        .with_text("{0}: Remove target attacking creature you control from combat and untap it."),
    )
}
