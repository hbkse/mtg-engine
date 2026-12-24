use crate::helpers::*;
use crate::ids::NECROTIC_SLIVER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Necrotic Sliver: All Slivers have "{3}, Sacrifice this permanent: Destroy target permanent."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECROTIC_SLIVER,
        "Necrotic Sliver",
        "{1}{W}{B}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::activated(
                vec![mana("{3}"), Cost::SacrificeThis],
                vec![TargetSpec::permanent()],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{3}, Sacrifice this permanent: Destroy target permanent."),
        ),
    }))
}
