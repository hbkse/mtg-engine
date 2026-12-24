use crate::ids::PHYREXIAN_SOULGORGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Phyrexian Soulgorger: Cumulative upkeep—Sacrifice a creature. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_SOULGORGER,
        "Phyrexian Soulgorger",
        "{3}",
        &["Phyrexian", "Construct"],
        8,
        8,
    )
    .also_type(CardType::Artifact)
    .with_supertype(Supertype::Snow)
    // Rule 701.21a: any creature its controller controls, itself included.
    .with_ability(Ability::cumulative_upkeep_with(
        ResolutionCost::Sacrifice {
            filter: ObjectFilter::creature(),
        },
        "Cumulative upkeep—Sacrifice a creature.",
    ))
}
