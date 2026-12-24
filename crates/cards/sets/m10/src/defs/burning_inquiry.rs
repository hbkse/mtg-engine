use crate::ids::BURNING_INQUIRY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Burning Inquiry: Each player draws three cards, then discards three cards at random.
pub fn card() -> CardDefinition {
    let each = |effect: Effect| Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(effect),
    };
    CardDefinition::sorcery(BURNING_INQUIRY, "Burning Inquiry", "{R}").spell(
        vec![],
        // Every player draws, then every player discards.
        Effect::seq(vec![
            each(Effect::DrawCards {
                player: PlayerRef::ThatPlayer,
                count: Amount::Fixed(3),
            }),
            each(Effect::DiscardAtRandom {
                player: PlayerRef::ThatPlayer,
                count: Amount::Fixed(3),
            }),
        ]),
    )
}
