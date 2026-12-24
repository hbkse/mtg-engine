use crate::ids::RITUAL_OF_REJUVENATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ritual of Rejuvenation: You gain 4 life. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RITUAL_OF_REJUVENATION, "Ritual of Rejuvenation", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![Effect::gain_life(4), Effect::draw(1)]),
    )
}
