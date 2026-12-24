use crate::helpers::*;
use crate::ids::DEFIANT_SALVAGER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Defiant Salvager: Sacrifice an artifact or creature: Put a +1/+1 counter on this creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFIANT_SALVAGER,
        "Defiant Salvager",
        "{2}{B}",
        &["Aetherborn", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::SacrificeMatching(artifact_or_creature())],
                vec![],
                plus_one_counter(Objects::This),
            )
        })
        .with_text("Sacrifice an artifact or creature: Put a +1/+1 counter on this creature. Activate only as a sorcery."),
    )
}
