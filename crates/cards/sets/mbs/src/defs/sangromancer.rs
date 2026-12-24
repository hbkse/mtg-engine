use crate::ids::SANGROMANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// Sangromancer: Flying
// Whenever a creature an opponent controls dies, you may gain 3 life.
// Whenever an opponent discards a card, you may gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANGROMANCER,
        "Sangromancer",
        "{2}{B}{B}",
        &["Vampire", "Shaman"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(3)),
            },
        )
        .with_text("Whenever a creature an opponent controls dies, you may gain 3 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::discarded(Who::Opponent)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(3)),
            },
        )
        .with_text("Whenever an opponent discards a card, you may gain 3 life."),
    )
}
