use crate::helpers::*;
use crate::ids::DEATHSPROUT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Deathsprout: Destroy target creature. Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEATHSPROUT, "Deathsprout", "{1}{B}{B}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        ]),
    )
}
