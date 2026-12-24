use crate::ids::STORM_OF_SARUMAN;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Storm of Saruman: Ward {3}
// Whenever you cast your second spell each turn, copy it, except the copy isn't legendary. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STORM_OF_SARUMAN, "Storm of Saruman", "{4}{U}{U}")
        .with_ability(Ability::ward("{3}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
                vec![],
                Effect::copy_spell(Objects::Triggering).copy_except(CopyExceptions {
                    not_legendary: true,
                    ..Default::default()
                }),
            )
            .with_text("Whenever you cast your second spell each turn, copy it, except the copy isn't legendary. You may choose new targets for the copy."),
        )
}
