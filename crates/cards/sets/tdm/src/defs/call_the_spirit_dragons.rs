use crate::ids::CALL_THE_SPIRIT_DRAGONS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Call the Spirit Dragons: Dragons you control have indestructible.
// At the beginning of your upkeep, for each color, put a +1/+1 counter on a Dragon you control of that color. If you put +1/+1 counters on five Dragons this way, you win the game.
pub fn card() -> CardDefinition {
    let dragons = || ObjectFilter::permanent().you_control().subtype("Dragon");
    // For each color, a Dragon of that color is chosen (not targeted); a
    // multicolored one may be chosen for several colors.
    let mut steps: Vec<Effect> = Color::ALL
        .iter()
        .flat_map(|c| {
            [
                Effect::choose_objects(PlayerRef::Controller, dragons().color(*c), 1)
                    .named("chosen"),
                Effect::PutCounters {
                    on: Objects::named("chosen"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            ]
        })
        .collect();
    // Rule 608.2c: the different Dragons given +1/+1 counters this way.
    let given_counters = Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::in_zone(FilterZone::Any).with(Predicate::EventsThisTurn {
                event: Box::new(
                    EventFilter::new(EventKind::CountersPut)
                        .with(EventPredicate::Counter(CounterKind::PlusOnePlusOne)),
                ),
                role: EventRole::Object,
                min: 1,
                max: None,
                window: Window::ThisResolution,
            }),
        ),
        what: Aggregate::Count,
    };
    // Rule 104.2a: you win when every opponent has lost.
    steps.push(Effect::when(
        Condition::AmountAtLeast {
            amount: given_counters,
            n: 5,
        },
        Effect::win_the_game(),
    ));
    CardDefinition::enchantment(
        CALL_THE_SPIRIT_DRAGONS,
        "Call the Spirit Dragons",
        "{W}{U}{B}{R}{G}",
    )
    .with_ability(Ability::grant(dragons(), Keyword::Indestructible))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::seq(steps),
        )
        .with_text("At the beginning of your upkeep, for each color, put a +1/+1 counter on a Dragon you control of that color. If you put +1/+1 counters on five Dragons this way, you win the game."),
    )
}
