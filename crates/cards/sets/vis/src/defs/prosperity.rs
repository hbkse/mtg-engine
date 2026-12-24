use crate::ids::PROSPERITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Prosperity: Each player draws X cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PROSPERITY, "Prosperity", "{X}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::EachPlayer,
            count: Amount::X,
        },
    )
}
