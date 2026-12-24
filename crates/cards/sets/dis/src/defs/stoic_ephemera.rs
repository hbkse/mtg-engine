use crate::ids::STOIC_EPHEMERA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Stoic Ephemera: Defender (This creature can't attack.)
// Flying
// When this creature blocks, sacrifice it at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STOIC_EPHEMERA,
        "Stoic Ephemera",
        "{2}{W}",
        &["Spirit"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            // Rules 603.7 / 511.2: a delayed trigger at end of combat.
            Effect::delayed(DelayedAt::EndOfCombat, Effect::sacrifice(Objects::This)),
        )
        .with_text("When this creature blocks, sacrifice it at end of combat."),
    )
}
