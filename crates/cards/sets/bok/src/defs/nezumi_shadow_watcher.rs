use crate::ids::NEZUMI_SHADOW_WATCHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Nezumi Shadow-Watcher: Sacrifice this creature: Destroy target Ninja.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEZUMI_SHADOW_WATCHER,
        "Nezumi Shadow-Watcher",
        "{B}",
        &["Rat", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Ninja"),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Sacrifice this creature: Destroy target Ninja."),
    )
}
