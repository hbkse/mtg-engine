use crate::ids::MEETING_OF_MINDS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Meeting of Minds: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MEETING_OF_MINDS, "Meeting of Minds", "{3}{U}")
        .with_keywords(&[Keyword::Convoke])
        .spell(vec![], Effect::draw(2))
}
