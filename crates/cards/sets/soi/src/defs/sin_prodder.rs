use crate::ids::SIN_PRODDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};

// Sin Prodder: Menace
// At the beginning of your upkeep, reveal the top card of your library. Any opponent may have you put that card into your graveyard. If a player does, this creature deals damage to that player equal to that card's mana value. Otherwise, put that card into your hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(SIN_PRODDER, "Sin Prodder", "{2}{R}", &["Devil"], 3, 2)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::Reveal(top()),
                    // Rule 608.2d: the opponent decides; two players, so
                    // the opponent.
                    Effect::ChosenBy {
                        chooser: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::ChoiceOf(vec![
                            Effect::seq(vec![
                                Effect::PutIntoGraveyard(top()).named("put away"),
                                Effect::DealDamage {
                                    from: Objects::This,
                                    to: DamageTo::Players(PlayerRef::EachOpponent),
                                    amount: Amount::Quantity {
                                        of: Objects::named("put away"),
                                        what: Quantity::ManaValue,
                                    },
                                },
                            ]).worded("Put that card into that player's graveyard, and Sin Prodder deals damage to you equal to its mana value"),
                            Effect::ReturnToHand(top()).worded("That player puts that card into their hand"),
                        ])),
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, reveal the top card of your library. Any opponent may have you put that card into your graveyard. If a player does, this creature deals damage to that player equal to that card's mana value. Otherwise, put that card into your hand."),
        )
}
