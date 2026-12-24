use crate::ids::BIRTHDAY_ESCAPE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Birthday Escape: Draw a card. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BIRTHDAY_ESCAPE, "Birthday Escape", "{U}").spell(
        vec![],
        Effect::seq(vec![Effect::draw(1), Effect::ring_tempts_you()]),
    )
}
