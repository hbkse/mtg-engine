use crate::helpers::*;
use crate::ids::FEAR_OF_MISSING_OUT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fear of Missing Out: When this creature enters, discard a card, then draw a card.
// Delirium — Whenever this creature attacks for the first time each turn, if there are four or more card types among cards in your graveyard, untap target creature. After this phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_MISSING_OUT,
        "Fear of Missing Out",
        "{1}{R}",
        &["Nightmare"],
        2,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::when_enters(Effect::seq(vec![discard(1), Effect::draw(1)])).with_text("When this creature enters, discard a card, then draw a card."),
    )
    .with_ability(
        Ability::triggered_if(
            // Rule 603.2: the first time it attacks this turn, whatever else happened.
            Trigger::On(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::NthAboutObject(1)),
            ),
            delirium(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::additional_combat_phase(),
            ]),
        )
        .with_text("Delirium — Whenever this creature attacks for the first time each turn, if there are four or more card types among cards in your graveyard, untap target creature. After this phase, there is an additional combat phase."),
    )
}
