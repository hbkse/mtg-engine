use crate::ids::SUDDEN_INSIGHT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sudden Insight: Draw a card for each different mana value among nonland cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_INSIGHT, "Sudden Insight", "{4}{U}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .not_type(CardType::Land),
                ),
                what: Aggregate::DistinctManaValues,
            },
        },
    )
}
