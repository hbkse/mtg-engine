use crate::ids::NECROSKITTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Necroskitter: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// Whenever a creature an opponent controls with a -1/-1 counter on it dies, you may return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECROSKITTER,
        "Necroskitter",
        "{1}{B}{B}",
        &["Elemental"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Wither])
    .with_ability(
        // The card is judged as it last existed.
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature()
                    .opponent_controls()
                    .with_counter(CounterKind::MinusOneMinusOne),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::put_onto_battlefield(Objects::Triggering)),
            },
        )
        .with_text("Whenever a creature an opponent controls with a -1/-1 counter on it dies, you may return that card to the battlefield under your control."),
    )
}
