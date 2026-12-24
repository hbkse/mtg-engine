use crate::helpers::*;
use crate::ids::JOURNEY_TO_THE_LOST_CITY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Journey to the Lost City: At the beginning of your upkeep, exile the top four cards of your library, then roll a d20.
// 1—9 | You may put a land card from among those cards onto the battlefield.
// 10—19 | Create a 2/2 green Wolf creature token, then put a +1/+1 counter on it for each creature card among those cards.
// 20 | Put all permanent cards exiled with this enchantment onto the battlefield, then sacrifice it.
pub fn card() -> CardDefinition {
    let among_those = |t: CardType| {
        ObjectFilter::in_zone(FilterZone::Any)
            .with_type(t)
            .among(Objects::named("exiled"))
    };
    CardDefinition::enchantment(JOURNEY_TO_THE_LOST_CITY, "Journey to the Lost City", "{3}{G}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::ExileWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(4)),
                })
                .named("exiled"),
                // Rules 706.1 / 706.3a.
                Effect::roll_die(
                    20,
                    vec![
                        (
                            1,
                            9,
                            Effect::ChooseCards {
                                chooser: PlayerRef::Controller,
                                from: CardSource::Those(Objects::named("exiled")),
                                filter: ObjectFilter::in_zone(FilterZone::Any)
                                    .with_type(CardType::Land),
                                min: 0,
                                max: 1,
                                destination: CardDestination::Battlefield,
                                rest: RestDestination::Stay,
                                together: vec![],
                            },
                        ),
                        (
                            10,
                            19,
                            Effect::seq(vec![
                                Effect::create_tokens(token("clb", token_ids::WOLF_2_2_GREEN), 1)
                                    .named("wolf"),
                                Effect::PutCounters {
                                    on: Objects::named("wolf"),
                                    counter: CounterKind::PlusOnePlusOne,
                                    count: count(among_those(CardType::Creature)),
                                },
                            ]),
                        ),
                        (
                            20,
                            20,
                            Effect::seq(vec![
                                Effect::put_onto_battlefield(Objects::Matching(
                                    permanent_card(FilterZone::Exile).exiled_with_source(),
                                )),
                                Effect::sacrifice(Objects::This),
                            ]),
                        ),
                    ],
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, exile the top four cards of your library, then roll a d20."),
    )
}
