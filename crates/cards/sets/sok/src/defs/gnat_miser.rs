use crate::ids::GNAT_MISER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ControllerFilter;

// Gnat Miser: Each opponent's maximum hand size is reduced by one.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GNAT_MISER, "Gnat Miser", "{B}", &["Rat", "Shaman"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(StaticAbility::MaximumHandSizeChange(Amount::Fixed(-1))),
        }))
}
