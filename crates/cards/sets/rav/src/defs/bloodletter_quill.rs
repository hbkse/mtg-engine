use crate::helpers::*;
use crate::ids::BLOODLETTER_QUILL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Bloodletter Quill: {2}, {T}, Put a blood counter on this artifact: Draw a card, then you lose 1 life for each blood counter on this artifact.
// {U}{B}: Remove a blood counter from this artifact.
pub fn card() -> CardDefinition {
    let blood = || CounterKind::Named("blood".into());
    CardDefinition::artifact(BLOODLETTER_QUILL, "Bloodletter Quill", "{3}")
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::PutCounter {
                        counter: blood(),
                        count: 1,
                    },
                ],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(blood()),
                        },
                    },
                ]),
            )
            .with_text("{2}, {T}, Put a blood counter on this artifact: Draw a card, then you lose 1 life for each blood counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{U}{B}")],
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: blood(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{U}{B}: Remove a blood counter from this artifact."),
        )
}
