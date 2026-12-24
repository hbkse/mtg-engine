use crate::helpers::*;
use crate::ids::ITAZURA_LINGERING_WICK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, DamageTo, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Itazura, Lingering Wick: At the beginning of your upkeep, exile the top three cards of your library. Each opponent secretly chooses a number 0 or greater. Then those numbers are revealed. Choose an opponent with the highest number. Itazura deals that much damage to them, then they may cast a spell from among those cards without paying its mana cost. You put a card from among them that wasn't cast this way into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ITAZURA_LINGERING_WICK, "Itazura, Lingering Wick", "{2}{U}{R}", &["Spirit"], 1, 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Two players: the one opponent has the highest number.
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(3)),
                    })
                    .named("exiled"),
                    Effect::SecretlyChooseNumbers {
                        players: PlayerRef::EachOpponent,
                        min: 0,
                        max: None,
                        not_chosen_before: false,
                        guess: None,
                        asked: 0,
                    },
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::seq(vec![
                            Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Players(PlayerRef::ThatPlayer),
                                amount: Amount::ChosenNumber,
                            },
                            Effect::may_cast(Objects::named("exiled"), true)
                                .cast_by(PlayerRef::ThatPlayer)
                                .casting_spells(ObjectFilter::spell()),
                        ])),
                    },
                    // The one cast is a new object, on the stack (rule 400.7).
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Those(Objects::named("exiled")),
                        filter: ObjectFilter::card_in_exile(),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, exile the top three cards of your library. Each opponent secretly chooses a number 0 or greater. Then those numbers are revealed. Choose an opponent with the highest number. Itazura deals that much damage to them, then they may cast a spell from among those cards without paying its mana cost. You put a card from among them that wasn't cast this way into your hand."),
        )
}
