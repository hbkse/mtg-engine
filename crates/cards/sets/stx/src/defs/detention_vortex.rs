use crate::helpers::*;
use crate::ids::DETENTION_VORTEX;
use mtg_engine_core::ability::{Ability, Activator, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Detention Vortex: Enchant nonland permanent
// Enchanted permanent can't attack or block, and its activated abilities can't be activated.
// {3}: Destroy this Aura. Only your opponents may activate this ability and only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DETENTION_VORTEX,
        "Detention Vortex",
        "{W}",
        nonland_permanent(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    // Mana abilities included (rule 602.5).
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(ObjectFilter::attached())))
    .with_ability(
        // Rules 602.1b / 602.5d.
        Ability::activated(vec![mana("{3}")], vec![], Effect::Destroy(Objects::This))
            .activated_by(Activator::Opponents)
            .activate_only_as_sorcery()
            .with_text("{3}: Destroy this Aura. Only your opponents may activate this ability and only as a sorcery."),
    )
}
