use crate::ids::ROOT_CAGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Root Cage: Mercenaries don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROOT_CAGE, "Root Cage", "{1}{G}")
        // Rule 502.3: a restriction on the untap step's untapping.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::permanent().subtype("Mercenary"),
            restriction: Restriction::DoesntUntap,
        }))
}
