use crate::ids::CONUNDRUM_SPHINX;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Conundrum Sphinx: Flying
// Whenever this creature attacks, each player chooses a card name. Then each player reveals the top card of their library. If the card a player revealed has the name they chose, that player puts it into their hand. If it doesn't, that player puts it on the bottom of their library.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::ThatPlayer,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        CONUNDRUM_SPHINX,
        "Conundrum Sphinx",
        "{2}{U}{U}",
        &["Sphinx"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                // Rules 608.2d / 101.4: every name is chosen first, in
                // APNAP order; each card is then judged by the name its
                // player chose.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChosenBy {
                        chooser: PlayerRef::ThatPlayer,
                        effect: Box::new(Effect::ChooseCardName(EnterChoiceKind::CardName)),
                    }),
                },
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::seq(vec![
                        Effect::Reveal(top()),
                        Effect::If {
                            condition: Condition::Matches {
                                what: top(),
                                filter: ObjectFilter::card_in_library().chosen_name(),
                            },
                            then: Box::new(Effect::ReturnToHand(top())),
                            otherwise: Some(Box::new(Effect::PutIntoLibrary {
                                what: top(),
                                position: LibraryPosition::Bottom,
                            })),
                        },
                    ])),
                },
            ]),
        )
        .with_text("Whenever this creature attacks, each player chooses a card name. Then each player reveals the top card of their library. If the card a player revealed has the name they chose, that player puts it into their hand. If it doesn't, that player puts it on the bottom of their library."),
    )
}
