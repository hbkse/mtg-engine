use crate::ids::POLAR_KRAKEN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;

// Polar Kraken: Trample
// This creature enters tapped.
// Cumulative upkeep—Sacrifice a land. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POLAR_KRAKEN,
        "Polar Kraken",
        "{8}{U}{U}{U}",
        &["Kraken"],
        11,
        11,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::cumulative_upkeep_with(
        ResolutionCost::Sacrifice {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
        },
        "Cumulative upkeep—Sacrifice a land.",
    ))
}
