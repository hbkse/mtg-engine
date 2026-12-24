use crate::ids::WIBBLY_WOBBLY_TIMEY_WIMEY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wibbly-wobbly, Timey-wimey: Time travel. (For each suspended card you own and each permanent you control with a time counter on it, you may add or remove a time counter.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        WIBBLY_WOBBLY_TIMEY_WIMEY,
        "Wibbly-wobbly, Timey-wimey",
        "{1}{U}",
    )
    .spell(
        vec![],
        Effect::seq(vec![Effect::time_travel(), Effect::draw(1)]),
    )
}
