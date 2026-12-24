use crate::helpers::*;
use crate::ids::RECURRING_INSIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Recurring Insight: Draw cards equal to the number of cards in target opponent's hand.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECURRING_INSIGHT, "Recurring Insight", "{4}{U}{U}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![TargetSpec::opponent()],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(ObjectFilter::card_in_hand().controlled_by_target(0)),
            },
        )
}
