use crate::ids::MARALEAF_RIDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Maraleaf Rider: Sacrifice a Food: Target creature blocks this creature this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARALEAF_RIDER,
        "Maraleaf Rider",
        "{1}{G}",
        &["Elf", "Knight"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Food").you_control(),
            )],
            vec![TargetSpec::creature()],
            Effect::must_block(Objects::Target(0), Objects::This),
        )
        .with_text("Sacrifice a Food: Target creature blocks this creature this turn if able."),
    )
}
