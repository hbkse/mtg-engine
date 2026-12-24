use crate::helpers::*;
use crate::ids::THASSAS_IRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Thassa's Ire: {3}{U}: You may tap or untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THASSAS_IRE, "Thassa's Ire", "{U}").with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("{3}{U}: You may tap or untap target creature."),
    )
}
