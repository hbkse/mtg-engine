use crate::helpers::*;
use crate::ids::MINDS_AGLOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Minds Aglow: Join forces — Starting with you, each player may pay any amount of mana. Each player draws X cards, where X is the total amount of mana paid this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MINDS_AGLOW, "Minds Aglow", "{U}").spell(
        vec![],
        Effect::seq(vec![
            join_forces(),
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::named(JOIN_FORCES),
            },
        ]),
    )
}
