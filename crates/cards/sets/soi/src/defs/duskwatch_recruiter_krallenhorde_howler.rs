use crate::helpers::*;
use crate::ids::DUSKWATCH_RECRUITER_KRALLENHORDE_HOWLER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Duskwatch Recruiter: {2}{G}: Look at the top three cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Krallenhorde Howler: Creature spells you cast cost {1} less to cast.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSKWATCH_RECRUITER_KRALLENHORDE_HOWLER,
        "Duskwatch Recruiter",
        "{1}{G}",
        &["Human", "Warrior", "Werewolf"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_text("{2}{G}: Look at the top three cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            DUSKWATCH_RECRUITER_KRALLENHORDE_HOWLER,
            "Krallenhorde Howler",
            "",
            &["Werewolf"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
            amount: 1,
            per: None,
        }))
        .with_ability(werewolf_transform_back()),
    )
}
