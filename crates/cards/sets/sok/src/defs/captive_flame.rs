use crate::helpers::*;
use crate::ids::CAPTIVE_FLAME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Captive Flame: {R}: Target creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CAPTIVE_FLAME, "Captive Flame", "{2}{R}").with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 0),
        )
        .with_text("{R}: Target creature gets +1/+0 until end of turn."),
    )
}
