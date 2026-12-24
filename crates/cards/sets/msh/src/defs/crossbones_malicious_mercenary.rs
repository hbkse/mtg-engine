use crate::helpers::*;
use crate::ids::CROSSBONES_MALICIOUS_MERCENARY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crossbones, Malicious Mercenary: Deathtouch
// Whenever another Villain you control enters, put a +1/+1 counter on Crossbones. He deals 2 damage to each opponent. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROSSBONES_MALICIOUS_MERCENARY,
        "Crossbones, Malicious Mercenary",
        "{3}{B}",
        &["Human", "Mercenary", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        // Rule 603.2h: only once each turn.
        Ability::triggered_once_per_turn(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Villain")
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                damage_each_opponent(2),
            ]),
        )
        .with_text("Whenever another Villain you control enters, put a +1/+1 counter on Crossbones. He deals 2 damage to each opponent. This ability triggers only once each turn."),
    )
}
