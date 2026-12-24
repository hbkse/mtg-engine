use crate::helpers::*;
use crate::ids::CRIMSON_MAGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Crimson Mage: {R}: Target creature you control gains haste until end of turn. (It can attack and {T} this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRIMSON_MAGE,
        "Crimson Mage",
        "{1}{R}",
        &["Human", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::creature().you_control()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text("{R}: Target creature you control gains haste until end of turn."),
    )
}
