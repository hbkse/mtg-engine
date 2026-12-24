use crate::ids::REVIVING_DOSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Reviving Dose: You gain 3 life.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVIVING_DOSE, "Reviving Dose", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![Effect::gain_life(3), Effect::draw(1)]),
    )
}
