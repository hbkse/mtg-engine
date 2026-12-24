use crate::ids::CONFRONT_THE_PAST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Confront the Past: Choose one —
// • Return target planeswalker card with mana value X or less from your graveyard to the battlefield.
// • Remove twice X loyalty counters from target planeswalker an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONFRONT_THE_PAST, "Confront the Past", "{X}{B}")
        .with_subtypes(&["Lesson"])
        .modal(vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Planeswalker)
                        .max_mana_value_amount(Amount::X),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Planeswalker)
                        .opponent_controls(),
                )],
                Effect::RemoveCounters {
                    from: Objects::Target(0),
                    counter: CounterKind::Loyalty,
                    count: Amount::Scaled(Box::new(Amount::X), 2),
                },
            ),
        ])
}
