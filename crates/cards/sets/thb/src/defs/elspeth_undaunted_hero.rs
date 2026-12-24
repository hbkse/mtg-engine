use crate::helpers::*;
use crate::ids::ELSPETH_UNDAUNTED_HERO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Elspeth, Undaunted Hero: +2: Put a +1/+1 counter on each of up to two target creatures.
// −2: Search your library and/or graveyard for a card named Sunlit Hoplite and put it onto the battlefield. If you search your library this way, shuffle.
// −8: Until end of turn, creatures you control gain flying and get +X/+X, where X is your devotion to white.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ELSPETH_UNDAUNTED_HERO,
        "Elspeth, Undaunted Hero",
        "{2}{W}{W}{W}",
        "Elspeth",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            plus_one_counter(Objects::EachTarget),
        )
        .with_text("+2: Put a +1/+1 counter on each of up to two target creatures."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_and_or(
                    vec![CardSource::Library, CardSource::Graveyard],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any).named("Sunlit Hoplite"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                )),
            },
        )
        .with_text("−2: Search your library and/or graveyard for a card named Sunlit Hoplite and put it onto the battlefield. If you search your library this way, shuffle."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Flying),
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Devotion(vec![Color::White]),
                    toughness: Amount::Devotion(vec![Color::White]),
                },
            ]),
        )
        .with_text("−8: Until end of turn, creatures you control gain flying and get +X/+X, where X is your devotion to white."),
    )
}
