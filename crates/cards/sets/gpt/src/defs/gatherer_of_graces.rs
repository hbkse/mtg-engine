use crate::helpers::*;
use crate::ids::GATHERER_OF_GRACES;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gatherer of Graces: This creature gets +1/+1 for each Aura attached to it.
// Sacrifice an Aura: Regenerate this creature.
pub fn card() -> CardDefinition {
    let per_aura = || count(ObjectFilter::permanent().subtype("Aura").attached_to_this());
    CardDefinition::creature(
        GATHERER_OF_GRACES,
        "Gatherer of Graces",
        "{1}{G}",
        &["Human", "Druid"],
        1,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: per_aura(),
        toughness: per_aura(),
    }))
    .with_ability(
        Ability::activated(
            // Any Aura you control, not only one attached to this creature.
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Aura").you_control(),
            )],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Sacrifice an Aura: Regenerate this creature."),
    )
}
