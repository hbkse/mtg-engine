use crate::ids::REVITALIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Revitalize: You gain 3 life.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVITALIZE, "Revitalize", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![Effect::gain_life(3), Effect::draw(1)]),
    )
}
