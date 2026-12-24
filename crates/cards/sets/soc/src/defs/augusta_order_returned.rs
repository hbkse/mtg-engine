use crate::helpers::*;
use crate::ids::AUGUSTA_ORDER_RETURNED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Augusta, Order Returned: Flying, vigilance
// Whenever Augusta attacks, each player exiles a card from their graveyard. When one or more nonland cards are exiled this way, put that many +1/+1 counters on target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUGUSTA_ORDER_RETURNED,
        "Augusta, Order Returned",
        "{2}{W}",
        &["Spirit", "Advisor"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                // Rules 101.4 / 608.2e: each player in turn order chooses,
                // then the chosen cards are exiled together.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(
                        Effect::ChooseCards {
                            chooser: PlayerRef::ThatPlayer,
                            from: CardSource::GraveyardOf(PlayerRef::ThatPlayer),
                            filter: ObjectFilter::card_in_graveyard(),
                            min: 1,
                            max: 1,
                            destination: CardDestination::Stay,
                            rest: RestDestination::Stay,
                            together: vec![],
                        }
                        .joining("chosen"),
                    ),
                },
                Effect::exile(Objects::named("chosen")).named("exiled"),
                Effect::SetX(count(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .not_type(CardType::Land)
                        .among(Objects::named("exiled")),
                )),
                // Rule 603.12: a reflexive trigger, if one or more were.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::X,
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                        effect: Box::new(Effect::PutCounters {
                            on: Objects::Target(0),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::X,
                        }),
                    },
                ),
            ]),
        )
        .with_text("Whenever Augusta attacks, each player exiles a card from their graveyard. When one or more nonland cards are exiled this way, put that many +1/+1 counters on target attacking creature."),
    )
}
