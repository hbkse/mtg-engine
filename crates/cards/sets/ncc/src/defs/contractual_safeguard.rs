use crate::helpers::*;
use crate::ids::CONTRACTUAL_SAFEGUARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Contractual Safeguard: Addendum — If you cast this spell during your main phase, put a shield counter on a creature you control. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// Choose a kind of counter on a creature you control. Put a counter of that kind on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONTRACTUAL_SAFEGUARD, "Contractual Safeguard", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::when(
                addendum(),
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                        .named("shielded"),
                    put_counters(Objects::named("shielded"), CounterKind::shield(), 1),
                ]),
            ),
            // The creature with the counter first, then which of its kinds.
            Effect::choose_objects(
                PlayerRef::Controller,
                creatures_you_control().with_any_counter(),
                1,
            )
            .named("chosen"),
            Effect::CounterOfChosenKind {
                on: Objects::named("chosen"),
                onto: Objects::Matching(
                    creatures_you_control().other_than(Objects::named("chosen")),
                ),
                only_if_lacking: false,
            },
        ]),
    )
}
