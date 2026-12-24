use crate::ids::FREYALISES_RADIANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Freyalise's Radiance: Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Snow permanents don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FREYALISES_RADIANCE, "Freyalise's Radiance", "{1}{G}")
        .with_ability(Ability::cumulative_upkeep("{2}"))
        // Rule 502.3: a restriction on the untap step's untapping.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::permanent().supertype(Supertype::Snow),
            restriction: Restriction::DoesntUntap,
        }))
}
