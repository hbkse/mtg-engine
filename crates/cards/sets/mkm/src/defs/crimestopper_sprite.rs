use crate::ids::CRIMESTOPPER_SPRITE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Crimestopper Sprite: As an additional cost to cast this spell, you may collect evidence 6. (Exile cards with total mana value 6 or greater from your graveyard.)
// Flying
// When this creature enters, tap target creature. If evidence was collected, put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRIMESTOPPER_SPRITE,
        "Crimestopper Sprite",
        "{2}{U}",
        &["Faerie", "Detective"],
        2,
        2,
    )
    .with_ability(Ability::OptionalAdditionalCost(Cost::collect_evidence(6)))
    .with_keywords(&[Flying])
    .with_ability(
        // Rules 701.59c / 400.7d: whether evidence was collected for the
        // spell it was.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::when(
                    Condition::AdditionalCostPaid,
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::Named("stun".to_string()),
                        count: Amount::Fixed(1),
                    },
                ),
            ]),
        )
        .with_text("When this creature enters, tap target creature. If evidence was collected, put a stun counter on it."),
    )
}
