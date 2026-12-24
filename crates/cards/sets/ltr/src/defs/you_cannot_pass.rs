use crate::helpers::*;
use crate::ids::YOU_CANNOT_PASS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// You Cannot Pass!: Destroy target creature that blocked or was blocked by a legendary creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(YOU_CANNOT_PASS, "You Cannot Pass!", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().blocked_or_blocked_by_this_turn(
                ObjectFilter::creature().supertype(Supertype::Legendary),
            ),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
