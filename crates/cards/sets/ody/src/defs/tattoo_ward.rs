use crate::helpers::*;
use crate::ids::TATTOO_WARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Tattoo Ward: Enchant creature
// Enchanted creature gets +1/+1 and has protection from enchantments. This effect doesn't remove this Aura.
// Sacrifice this Aura: Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TATTOO_WARD,
        "Tattoo Ward",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    // Rule 702.16n: only this Aura stays attached despite it.
    .with_ability(attached_has(Ability::ProtectionKeepingAuras {
        from: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Enchantment),
        keeps: ObjectFilter::attached_self(),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Sacrifice this Aura: Destroy target enchantment."),
    )
}
