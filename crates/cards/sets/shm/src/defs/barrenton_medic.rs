use crate::ids::BARRENTON_MEDIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Barrenton Medic: {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// Put a -1/-1 counter on this creature: Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARRENTON_MEDIC,
        "Barrenton Medic",
        "{4}{W}",
        &["Kithkin", "Cleric"],
        0,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text("{T}: Prevent the next 1 damage that would be dealt to any target this turn."),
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
