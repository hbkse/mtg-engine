use crate::helpers::*;
use crate::ids::ALAUNDO_THE_SEER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Alaundo the Seer: {T}: Draw a card, then exile a card from your hand and put a number of time counters on it equal to its mana value. It gains "When the last time counter is removed from this card, if it's exiled, you may cast it without paying its mana cost. If you cast a creature spell this way, it gains haste until end of turn." Then remove a time counter from each other card you own in exile.
pub fn card() -> CardDefinition {
    let time = CounterKind::time;
    // As suspend's last ability (702.62a), but the haste lasts until end of
    // turn.
    let cast_it = Ability::triggered_in_exile(
        Trigger::counters_removed(ObjectFilter::card_in_exile().this(), time(), true),
        Some(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::card_in_exile(),
        }),
        vec![],
        Effect::seq(vec![
            Effect::may_cast(Objects::This, true),
            Effect::when(
                Condition::Matches {
                    what: Objects::CastThisWay,
                    filter: ObjectFilter::spell().with_type(CardType::Creature),
                },
                Effect::gain_keyword(Objects::CastThisWay, Keyword::Haste),
            ),
        ]),
    )
    .with_text("When the last time counter is removed from this card, if it's exiled, you may cast it without paying its mana cost. If you cast a creature spell this way, it gains haste until end of turn.");
    CardDefinition::creature(ALAUNDO_THE_SEER, "Alaundo the Seer", "{2}{G}{U}", &["Human", "Shaman"], 3, 5)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_hand().you_own(),
                        1,
                    )
                    .named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    Effect::PutCounters {
                        on: Objects::named("exiled"),
                        counter: time(),
                        count: Amount::Quantity {
                            of: Objects::named("exiled"),
                            what: Quantity::ManaValue,
                        },
                    },
                    Effect::Continuous {
                        what: Objects::named("exiled"),
                        kind: ContinuousEffectKind::GainAbility(Box::new(cast_it)),
                        until_end_of_turn: false,
                    },
                    Effect::RemoveCounters {
                        from: Objects::Matching(
                            ObjectFilter::card_in_exile()
                                .you_own()
                                .with_counter(time())
                                .other_than(Objects::named("exiled")),
                        ),
                        counter: time(),
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("{T}: Draw a card, then exile a card from your hand and put a number of time counters on it equal to its mana value. It gains \"When the last time counter is removed from this card, if it's exiled, you may cast it without paying its mana cost. If you cast a creature spell this way, it gains haste until end of turn.\" Then remove a time counter from each other card you own in exile."),
        )
}
