use crate::helpers::*;
use crate::ids::CINDERHAZE_WRETCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Cinderhaze Wretch: {T}: Target player discards a card. Activate only during your turn.
// Put a -1/-1 counter on this creature: Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CINDERHAZE_WRETCH,
        "Cinderhaze Wretch",
        "{4}{B}",
        &["Elemental", "Shaman"],
        3,
        2,
    )
    .with_ability(
        activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
            false,
            false,
            Some(Condition::YourTurn),
        )
        .with_text("{T}: Target player discards a card. Activate only during your turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PutCounter {
                counter: CounterKind::MinusOneMinusOne,
                count: 1,
            }],
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Put a -1/-1 counter on this creature: Untap this creature."),
    )
}
