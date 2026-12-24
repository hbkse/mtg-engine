use crate::ids::CHANDRA_FIRE_ARTISAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Chandra, Fire Artisan: Whenever one or more loyalty counters are removed from Chandra, she deals that much damage to target opponent or planeswalker.
// +1: Exile the top card of your library. You may play it this turn.
// −7: Exile the top seven cards of your library. You may play them this turn.
pub fn card() -> CardDefinition {
    let exile_and_play = |n: i32| {
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(n)),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms::default(),
            },
        ])
    };
    CardDefinition::planeswalker(
        CHANDRA_FIRE_ARTISAN,
        "Chandra, Fire Artisan",
        "{2}{R}{R}",
        "Chandra",
        4,
    )
    .legendary()
    .with_ability(
        // Rules 606.4 / 122.1: her own loyalty costs remove counters too.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::CountersRemoved)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::Counter(CounterKind::Loyalty)),
            ),
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
            ]))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever one or more loyalty counters are removed from Chandra, she deals that much damage to target opponent or planeswalker."),
    )
    .with_ability(
        Ability::loyalty(1, vec![], exile_and_play(1))
            .with_text("+1: Exile the top card of your library. You may play it this turn."),
    )
    .with_ability(
        Ability::loyalty(-7, vec![], exile_and_play(7))
            .with_text("−7: Exile the top seven cards of your library. You may play them this turn."),
    )
}
