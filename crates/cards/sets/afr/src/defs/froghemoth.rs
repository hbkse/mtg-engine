use crate::ids::FROGHEMOTH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Froghemoth: Trample, haste
// Whenever this creature deals combat damage to a player, exile up to that many target cards from their graveyard. Put a +1/+1 counter on this creature for each creature card exiled this way. You gain 1 life for each noncreature card exiled this way.
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    let count = |f: ObjectFilter| Amount::Aggregate {
        over: Objects::Matching(f),
        what: Aggregate::Count,
    };
    CardDefinition::creature(
        FROGHEMOTH,
        "Froghemoth",
        "{3}{G}{G}",
        &["Frog", "Horror"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            // Rule 601.2c: "up to that many", the damage dealt.
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TriggeringPlayer),
            )
            .up_to(Amount::EventAmount)],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget).named("exiled"),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: count(exiled().with_type(CardType::Creature)),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(exiled().not_type(CardType::Creature)),
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, exile up to that many target cards from their graveyard. Put a +1/+1 counter on this creature for each creature card exiled this way. You gain 1 life for each noncreature card exiled this way."),
    )
}
