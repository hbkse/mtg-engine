use crate::ids::KITHKIN_ARMOR;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kithkin Armor: Enchant creature
// Enchanted creature can't be blocked by creatures with power 3 or greater.
// Sacrifice this Aura: The next time a source of your choice would deal damage to enchanted creature this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KITHKIN_ARMOR,
        "Kithkin Armor",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(3)),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            DamageShield::to(DamageTo::Each(
                ObjectFilter::creature().among(Objects::Attached),
            ))
            .next_time()
            .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
        )
        .with_text("Sacrifice this Aura: The next time a source of your choice would deal damage to enchanted creature this turn, prevent that damage."),
    )
}
