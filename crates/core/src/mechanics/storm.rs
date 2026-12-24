//! Storm (rule 702.40): a triggered ability of a spell, built from "when
//! you cast this spell" (it functions on the stack, 113.6k) and a copy of
//! the spell for each spell cast before it this turn
//! (`Amount::spells_cast_this_turn_before`: the spells cast before it
//! became cast, rule 601.2i, not those cast in response to the trigger);
//! nothing in the engine knows
//! about it. Rule 702.40b: each instance triggers separately. "[Spells] you
//! cast have storm" grants it as the spell is cast
//! (`StaticAbility::SpellsYouCastHave`, rule 610.5), in time to trigger.

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Effect, Objects};
use crate::event::{EventFilter, EventKind};

impl Ability {
    /// Storm (rule 702.40a): "When you cast this spell, copy it for each other
    /// spell that was cast before it this turn. If the spell has any targets,
    /// you may choose new targets for any of the copies."
    pub fn storm() -> Ability {
        Self::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::copy_spell(Objects::Triggering).times(Amount::spells_cast_this_turn_before(
                EventFilter::new(EventKind::SpellCast),
                Objects::Triggering,
            )),
        )
        .with_text("Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)")
    }
}
