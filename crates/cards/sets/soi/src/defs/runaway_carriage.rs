use crate::ids::RUNAWAY_CARRIAGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Runaway Carriage: Trample
// When this creature attacks or blocks, sacrifice it at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNAWAY_CARRIAGE,
        "Runaway Carriage",
        "{4}",
        &["Construct"],
        5,
        6,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::attacks(ObjectFilter::attached_self()),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            // Rules 603.7 / 511.2: a delayed trigger at end of combat.
            Effect::delayed(DelayedAt::EndOfCombat, Effect::sacrifice(Objects::This)),
        )
        .with_text("When this creature attacks or blocks, sacrifice it at end of combat."),
    )
}
