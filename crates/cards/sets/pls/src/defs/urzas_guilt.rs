use crate::helpers::*;
use crate::ids::URZAS_GUILT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Urza's Guilt: Each player draws two cards, then discards three cards, then loses 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(URZAS_GUILT, "Urza's Guilt", "{2}{U}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(2),
            },
            discard_for(3, PlayerRef::EachPlayer),
            lose(4, PlayerRef::EachPlayer),
        ]),
    )
}
