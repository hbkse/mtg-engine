use crate::ids::THREEFOLD_SIGNAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Threefold Signal: When this artifact enters, scry 3.
// Each spell you cast that's exactly three colors has replicate {3}. (When you cast it, copy it for each time you paid its replicate cost. You may choose new targets for the copies. A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THREEFOLD_SIGNAL, "Threefold Signal", "{3}")
        .with_ability(
            Ability::when_enters(Effect::scry(3)).with_text("When this artifact enters, scry 3."),
        )
        // Rule 105.2: exactly three colors.
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().with(Predicate::ColorCount {
                min: Some(3),
                max: Some(3),
            }),
            ability: Box::new(Ability::replicate("{3}")),
        }))
}
