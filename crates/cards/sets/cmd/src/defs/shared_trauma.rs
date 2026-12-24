use crate::helpers::*;
use crate::ids::SHARED_TRAUMA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Shared Trauma: Join forces — Starting with you, each player may pay any amount of mana. Each player mills X cards, where X is the total amount of mana paid this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHARED_TRAUMA, "Shared Trauma", "{B}").spell(
        vec![],
        Effect::seq(vec![
            join_forces(),
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::named(JOIN_FORCES),
            },
        ]),
    )
}
