use crate::ids::DOMRI_RADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Domri Rade: +1: Look at the top card of your library. If it's a creature card, you may reveal it and put it into your hand.
// −2: Target creature you control fights another target creature.
// −7: You get an emblem with "Creatures you control have double strike, trample, hexproof, and haste."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(DOMRI_RADE, "Domri Rade", "{1}{R}{G}", "Domri", 3)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("+1: Look at the top card of your library. If it's a creature card, you may reveal it and put it into your hand."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![
                    TargetSpec::object(ObjectFilter::creature().you_control()),
                    TargetSpec::object(ObjectFilter::creature().other_than_target(0)).separate_word(),
                ],
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            )
            .with_text("−2: Target creature you control fights another target creature."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: [
                        Keyword::DoubleStrike,
                        Keyword::Trample,
                        Keyword::Hexproof,
                        Keyword::Haste,
                    ]
                    .into_iter()
                    .map(|k| Ability::grant(ObjectFilter::creature().you_control(), k))
                    .collect(),
                },
            )
            .with_text("−7: You get an emblem with \"Creatures you control have double strike, trample, hexproof, and haste.\""),
        )
}
