use crate::helpers::*;
use crate::ids::FLITTERWING_NUISANCE;
use mtg_engine_core::ability::{
    Ability, Cost, DamageRecipient, Keyword::Flying, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Flitterwing Nuisance: Flying
// This creature enters with a -1/-1 counter on it.
// {2}{U}, Remove a counter from this creature: Whenever a creature you control deals combat damage to a player or planeswalker this turn, draw a card.
pub fn card() -> CardDefinition {
    // "Deals combat damage to a player or planeswalker": to a player, or to
    // a permanent that's a planeswalker.
    let to_player_or_planeswalker = Trigger::AnyOf(vec![
        Trigger::deals_damage(
            creatures_you_control(),
            Some(true),
            DamageRecipient::Player(Who::Any),
        ),
        Trigger::On(
            EventFilter::new(EventKind::DamageDealt)
                .source(creatures_you_control())
                .with(EventPredicate::Combat(true))
                .object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
        ),
    ]);
    CardDefinition::creature(
        FLITTERWING_NUISANCE,
        "Flitterwing Nuisance",
        "{U}",
        &["Faerie", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{U}"),
                Cost::remove_counters_from(ObjectFilter::attached_self(), None, 1),
            ],
            vec![],
            // Rule 603.7b: a delayed triggered ability that triggers each
            // time until the turn ends.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(to_player_or_planeswalker)),
                Effect::draw(1),
            ),
        )
        .with_text("{2}{U}, Remove a counter from this creature: Whenever a creature you control deals combat damage to a player or planeswalker this turn, draw a card."),
    )
}
