use crate::helpers::*;
use crate::ids::RESPLENDENT_MARSHAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Resplendent Marshal: Flying
// When this creature enters or dies, you may exile another creature card from your graveyard. When you do, put a +1/+1 counter on each creature you control other than this creature that shares a creature type with the exiled card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESPLENDENT_MARSHAL,
        "Resplendent Marshal",
        "{1}{W}{W}",
        &["Angel", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: creature_card_in_your_graveyard().other(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("taken"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::PutCounters {
                            on: Objects::Matching(
                                creatures_you_control().other().shares(
                                    SharedQuality::CreatureType,
                                    ObjectFilter::in_zone(FilterZone::Any)
                                        .among(Objects::named("taken")),
                                ),
                            ),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(1),
                        }),
                    },
                ),
            ]),
        )
        .with_text("When this creature enters or dies, you may exile another creature card from your graveyard. When you do, put a +1/+1 counter on each creature you control other than this creature that shares a creature type with the exiled card."),
    )
}
