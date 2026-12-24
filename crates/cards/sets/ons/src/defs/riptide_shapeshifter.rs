use crate::helpers::*;
use crate::ids::RIPTIDE_SHAPESHIFTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Riptide Shapeshifter: {2}{U}{U}, Sacrifice this creature: Choose a creature type. Reveal cards from the top of your library until you reveal a creature card of that type. Put that card onto the battlefield and shuffle the rest into your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPTIDE_SHAPESHIFTER,
        "Riptide Shapeshifter",
        "{3}{U}{U}",
        &["Shapeshifter"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{U}"), Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .chosen_type(),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::ShuffleLibrary,
                    count: None,
                    choose: None,
                },
            ]),
        )
        .with_text("{2}{U}{U}, Sacrifice this creature: Choose a creature type. Reveal cards from the top of your library until you reveal a creature card of that type. Put that card onto the battlefield and shuffle the rest into your library."),
    )
}
