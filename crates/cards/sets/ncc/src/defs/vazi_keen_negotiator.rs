use crate::helpers::*;
use crate::ids::VAZI_KEEN_NEGOTIATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vazi, Keen Negotiator: Haste
// {T}: Target opponent creates X Treasure tokens, where X is the number of Treasure tokens you created this turn.
// Whenever an opponent casts a spell or activates an ability, if mana from a Treasure was spent to cast it or activate it, put a +1/+1 counter on target creature, then draw a card.
pub fn card() -> CardDefinition {
    let treasure = || ObjectFilter::permanent().subtype("Treasure");
    CardDefinition::creature(VAZI_KEEN_NEGOTIATOR, "Vazi, Keen Negotiator", "{2}{B}{R}{G}", &["Human", "Advisor"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::opponent()],
                Effect::create_tokens_for(
                    PlayerRef::Target(0),
                    token("snc", token_ids::TREASURE),
                    // Rules 111.1 / 111.2: a token enters only by being
                    // created, and its creator is its owner.
                    Amount::count_this_turn(EventFilter::enters(treasure().token(true).you_own())),
                ),
            )
            .with_text("{T}: Target opponent creates X Treasure tokens, where X is the number of Treasure tokens you created this turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::On(
                        EventFilter::cast(Who::Opponent, ObjectFilter::spell())
                            .with(EventPredicate::ManaSpentFrom(treasure())),
                    ),
                    Trigger::On(
                        EventFilter::new(EventKind::AbilityActivated)
                            .by(Who::Opponent)
                            .with(EventPredicate::IncludingManaAbilities)
                            .with(EventPredicate::ManaSpentFrom(treasure())),
                    ),
                ]),
                vec![TargetSpec::creature()],
                Effect::seq(vec![plus_one_counter(Objects::Target(0)), Effect::draw(1)]),
            )
            .with_text("Whenever an opponent casts a spell or activates an ability, if mana from a Treasure was spent to cast it or activate it, put a +1/+1 counter on target creature, then draw a card."),
        )
}
