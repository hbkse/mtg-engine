use crate::helpers::*;
use crate::ids::SEASON_OF_GATHERING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Season of Gathering: Choose up to five {P} worth of modes. You may choose the same mode more than once.
// {P} — Put a +1/+1 counter on a creature you control. It gains vigilance and trample until end of turn.
// {P}{P} — Choose artifact or enchantment. Destroy all permanents of the chosen type.
// {P}{P}{P} — Draw cards equal to the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEASON_OF_GATHERING, "Season of Gathering", "{4}{G}{G}").pawprint_modes(
        5,
        vec![
            (
                1,
                vec![],
                // "A creature you control" is chosen on resolution, not targeted.
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                        .named("chosen"),
                    Effect::PutCounters {
                        on: Objects::named("chosen"),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                    Effect::gain_keyword(Objects::named("chosen"), Keyword::Vigilance),
                    Effect::gain_keyword(Objects::named("chosen"), Keyword::Trample),
                ]),
            ),
            (
                2,
                vec![],
                Effect::ChoiceOf(vec![
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    )),
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                    )),
                ]),
            ),
            (
                3,
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::GreatestPower,
                    },
                },
            ),
        ],
    )
}
