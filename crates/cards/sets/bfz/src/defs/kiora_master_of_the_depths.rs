use crate::helpers::*;
use crate::ids::KIORA_MASTER_OF_THE_DEPTHS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Kiora, Master of the Depths: +1: Untap up to one target creature and up to one target land.
// −2: Reveal the top four cards of your library. You may put a creature card and/or a land card from among them into your hand. Put the rest into your graveyard.
// −8: You get an emblem with "Whenever a creature you control enters, you may have it fight target creature." Then create three 8/8 blue Octopus creature tokens.
pub fn card() -> CardDefinition {
    let creature_card = || ObjectFilter::card_in_library().with_type(CardType::Creature);
    let land_card = || ObjectFilter::card_in_library().with_type(CardType::Land);
    CardDefinition::planeswalker(
        KIORA_MASTER_OF_THE_DEPTHS,
        "Kiora, Master of the Depths",
        "{2}{G}{U}",
        "Kiora",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![
                TargetSpec::creature().optional(),
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .optional()
                    .separate_word(),
            ],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::Untap(Objects::Target(1)),
            ]),
        )
        .with_text("+1: Untap up to one target creature and up to one target land."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                Effect::reveal_top(Amount::Fixed(4)),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library()
                        .any_type(&[CardType::Creature, CardType::Land]),
                    min: 0,
                    max: 2,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Graveyard,
                    together: vec![Together::EachMatchesADifferent(vec![
                        creature_card(),
                        land_card(),
                    ])],
                },
            ]),
        )
        .with_text("−2: Reveal the top four cards of your library. You may put a creature card and/or a land card from among them into your hand. Put the rest into your graveyard."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::seq(vec![
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::triggered(
                        Trigger::enters(creatures_you_control()),
                        vec![TargetSpec::creature()],
                        Effect::Optional {
                            effect: Box::new(Effect::Fight {
                                a: Objects::Triggering,
                                b: Objects::Target(0),
                            }),
                        },
                    )],
                },
                Effect::create_tokens(token("bfz", token_ids::OCTOPUS), 3),
            ]),
        )
        .with_text("−8: You get an emblem with \"Whenever a creature you control enters, you may have it fight target creature.\" Then create three 8/8 blue Octopus creature tokens."),
    )
}
