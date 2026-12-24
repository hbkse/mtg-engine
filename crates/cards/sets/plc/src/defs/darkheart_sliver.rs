use crate::ids::DARKHEART_SLIVER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Darkheart Sliver: All Slivers have "Sacrifice this permanent: You gain 3 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARKHEART_SLIVER,
        "Darkheart Sliver",
        "{B}{G}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::gain_life(3))
                .with_text("Sacrifice this permanent: You gain 3 life."),
        ),
    }))
}
