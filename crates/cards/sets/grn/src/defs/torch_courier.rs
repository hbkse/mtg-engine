use crate::ids::TORCH_COURIER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Torch Courier: Haste
// Sacrifice this creature: Another target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TORCH_COURIER, "Torch Courier", "{R}", &["Goblin"], 1, 1)
        .with_keywords(&[Haste])
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::creature().other()],
                Effect::gain_keyword(Objects::Target(0), Haste),
            )
            .with_text(
                "Sacrifice this creature: Another target creature gains haste until end of turn.",
            ),
        )
}
