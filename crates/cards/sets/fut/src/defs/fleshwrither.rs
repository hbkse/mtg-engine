use crate::ids::FLESHWRITHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Fleshwrither: Transfigure {1}{B}{B} ({1}{B}{B}, Sacrifice this creature: Search your library for a creature card with the same mana value as this creature, put that card onto the battlefield, then shuffle. Transfigure only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLESHWRITHER, "Fleshwrither", "{2}{B}{B}", &["Horror"], 3, 3)
        .with_ability(Ability::transfigure("{1}{B}{B}"))
}
