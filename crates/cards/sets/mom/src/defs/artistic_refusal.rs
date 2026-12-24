use crate::helpers::*;
use crate::ids::ARTISTIC_REFUSAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Artistic Refusal: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Choose one or both —
// • Counter target spell.
// • Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARTISTIC_REFUSAL, "Artistic Refusal", "{4}{U}{U}")
        .with_keywords(&[Keyword::Convoke])
        .modal_choose(
            2,
            false,
            vec![
                (vec![TargetSpec::spell()], Effect::counter(0)),
                (vec![], Effect::seq(vec![Effect::draw(2), discard(1)])),
            ],
        )
        .choosing_at_least(1)
}
