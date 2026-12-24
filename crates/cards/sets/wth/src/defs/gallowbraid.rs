use crate::ids::GALLOWBRAID;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, ResolutionCost};

// Gallowbraid: Trample
// Cumulative upkeep—Pay 1 life. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALLOWBRAID,
        "Gallowbraid",
        "{3}{B}{B}",
        &["Phyrexian", "Horror"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::cumulative_upkeep_with(
        ResolutionCost::Life {
            amount: Amount::Fixed(1),
        },
        "Cumulative upkeep—Pay 1 life.",
    ))
}
