use crate::ids::UNEXPECTED_RESULTS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unexpected Results: Shuffle your library, then reveal the top card. If it's a nonland card, you may cast it without paying its mana cost. If it's a land card, you may put it onto the battlefield and return Unexpected Results to its owner's hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::sorcery(UNEXPECTED_RESULTS, "Unexpected Results", "{2}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
            Effect::Reveal(top()),
            Effect::if_else(
                Condition::Matches {
                    what: top(),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                },
                // Rule 608.2n: the spell goes to its owner's hand as it resolves,
                // only if the land was put onto the battlefield.
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: top(),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                        Effect::ReturnToHand(Objects::This),
                    ])),
                },
                Effect::CastIfAble {
                    less: 0,
                    what: top(),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                },
            ),
        ]),
    )
}
