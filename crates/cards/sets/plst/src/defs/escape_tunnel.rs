use crate::helpers::*;
use crate::ids::ESCAPE_TUNNEL;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Escape Tunnel: {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// {T}, Sacrifice this land: Target creature with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(ESCAPE_TUNNEL, "Escape Tunnel")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                search_basic_lands(1, CardDestination::BattlefieldTapped),
            )
            .with_text("{T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("{T}, Sacrifice this land: Target creature with power 2 or less can't be blocked this turn."),
        )
}
