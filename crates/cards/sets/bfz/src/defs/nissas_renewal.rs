use crate::helpers::*;
use crate::ids::NISSAS_RENEWAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};

// Nissa's Renewal: Search your library for up to three basic land cards, put them onto the battlefield tapped, then shuffle. You gain 7 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NISSAS_RENEWAL, "Nissa's Renewal", "{5}{G}").spell(
        vec![],
        Effect::seq(vec![
            search_basic_lands(3, CardDestination::BattlefieldTapped),
            Effect::gain_life(7),
        ]),
    )
}
