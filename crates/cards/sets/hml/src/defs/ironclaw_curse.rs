use crate::ids::IRONCLAW_CURSE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Ironclaw Curse: Enchant creature
// Enchanted creature gets -0/-1.
// Enchanted creature can't block creatures with power equal to or greater than the enchanted creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        IRONCLAW_CURSE,
        "Ironclaw Curse",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, -1))
    // Rule 509.1b: a restriction on blocking, the power compared with
    // the enchanted creature's toughness as blockers are declared.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().min_power_amount(
            Amount::Quantity {
                of: Objects::Attached,
                what: Quantity::Toughness,
            },
        )),
    }))
}
