use crate::helpers::*;
use crate::ids::ZEPHYR_CHARGE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Zephyr Charge: {1}{U}: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ZEPHYR_CHARGE, "Zephyr Charge", "{1}{U}").with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Flying),
        )
        .with_text("{1}{U}: Target creature gains flying until end of turn."),
    )
}
