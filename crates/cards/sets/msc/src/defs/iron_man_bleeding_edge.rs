use crate::ids::IRON_MAN_BLEEDING_EDGE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Iron Man, Bleeding Edge: Flying
// Whenever you cast an artifact spell, you may copy it, except the copy isn't legendary. Do this only once each turn. (The copy becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRON_MAN_BLEEDING_EDGE, "Iron Man, Bleeding Edge", "{3}{U}{U}", &["Human", "Hero"], 3, 5)
.also_type(CardType::Artifact)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(
    Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
    vec![],
    Effect::Optional {
        // Rule 603.2h: once the copy was made, it doesn't trigger again
        // this turn.
        effect: Box::new(Effect::seq(vec![
            Effect::DoneOnceThisTurn,
            Effect::copy_spell_same_targets(Objects::Triggering).copy_except(CopyExceptions { not_legendary: true, ..Default::default() }),
        ])),
    },
).do_only_once_each_turn().with_text("Whenever you cast an artifact spell, you may copy it, except the copy isn't legendary. Do this only once each turn."))
}
