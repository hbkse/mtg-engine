use crate::helpers::*;
use crate::ids::SCREECHING_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Screeching Griffin: Flying
// {R}: Target creature can't block this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREECHING_GRIFFIN,
        "Screeching Griffin",
        "{3}{W}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::creature()],
            // The filter is judged with this creature as "this".
            Effect::restrict(
                Objects::Target(0),
                Restriction::CantBlockCreatures(ObjectFilter::attached_self()),
            ),
        )
        .with_text("{R}: Target creature can't block this creature this turn."),
    )
}
