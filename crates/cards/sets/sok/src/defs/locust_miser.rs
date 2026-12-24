use crate::ids::LOCUST_MISER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ControllerFilter;

// Locust Miser: Each opponent's maximum hand size is reduced by two.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOCUST_MISER,
        "Locust Miser",
        "{2}{B}{B}",
        &["Rat", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ForPlayers {
        players: ControllerFilter::Opponent,
        ability: Box::new(StaticAbility::MaximumHandSizeChange(Amount::Fixed(-2))),
    }))
}
