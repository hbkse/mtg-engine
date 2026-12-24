use crate::ids::ABERRANT_RETURN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aberrant Return: Put one, two, or three target creature cards from graveyards onto the battlefield under your control. Each of them enters with an additional -1/-1 counter on it.
pub fn card() -> CardDefinition {
    let creature_card =
        || TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature));
    CardDefinition::sorcery(ABERRANT_RETURN, "Aberrant Return", "{4}{B}{B}").spell(
        // Rule 601.2c: one, two, or three different cards.
        vec![
            creature_card(),
            creature_card().optional(),
            creature_card().optional(),
        ],
        // Rule 122.6a.
        Effect::PutOntoBattlefield {
            what: Objects::EachTarget,
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![(CounterKind::MinusOneMinusOne, Amount::Fixed(1))],
        },
    )
}
