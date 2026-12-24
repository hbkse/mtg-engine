use crate::ids::IVY_GLEEFUL_SPELLTHIEF;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ivy, Gleeful Spellthief: Flying
// Whenever a player casts a spell that targets only a single creature other than Ivy, you may copy that spell. The copy targets Ivy. (A copy of an Aura spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IVY_GLEEFUL_SPELLTHIEF,
        "Ivy, Gleeful Spellthief",
        "{G}{U}",
        &["Faerie", "Rogue"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            // Rule 115.9c: it targets only that one creature.
            Trigger::casts(
                Who::Any,
                ObjectFilter::spell().targets_only(ObjectFilter::creature().other()),
            ),
            vec![],
            Effect::Optional {
                // Rule 707.10e: the copy targets Ivy; no copy if Ivy
                // isn't a legal target for it.
                effect: Box::new(Effect::copy_spell_targeting(Objects::Triggering, Objects::This)),
            },
        )
        .with_text("Whenever a player casts a spell that targets only a single creature other than Ivy, you may copy that spell. The copy targets Ivy."),
    )
}
