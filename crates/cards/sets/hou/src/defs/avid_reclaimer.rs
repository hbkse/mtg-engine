use crate::helpers::*;
use crate::ids::AVID_RECLAIMER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Avid Reclaimer: {T}: Add {G} or {U}. If you control a Nissa planeswalker, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVID_RECLAIMER,
        "Avid Reclaimer",
        "{2}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(tap_mana_ability(Effect::seq(vec![
        Effect::produce(ManaProduce::Choice {
            options: vec![ManaType::Green, ManaType::Blue],
            count: 1,
        }),
        Effect::when(
            control_at_least(planeswalker().subtype("Nissa"), 1),
            Effect::gain_life(2),
        ),
    ])))
}
