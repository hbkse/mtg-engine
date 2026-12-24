use crate::helpers::*;
use crate::ids::FIRES_OF_YAVIMAYA;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fires of Yavimaya: Creatures you control have haste.
// Sacrifice this enchantment: Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIRES_OF_YAVIMAYA, "Fires of Yavimaya", "{1}{R}{G}")
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::pump(0, 2, 2),
            )
            .with_text("Sacrifice this enchantment: Target creature gets +2/+2 until end of turn."),
        )
}
