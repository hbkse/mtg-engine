use crate::helpers::*;
use crate::ids::WHIP_SERGEANT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Whip Sergeant: {R}: Target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHIP_SERGEANT,
        "Whip Sergeant",
        "{2}{R}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Haste),
        )
        .with_text("{R}: Target creature gains haste until end of turn."),
    )
}
