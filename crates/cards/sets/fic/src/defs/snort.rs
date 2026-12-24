use crate::helpers::*;
use crate::ids::SNORT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Snort: Each player may discard their hand and draw five cards. Then Snort deals 5 damage to each opponent who discarded their hand this way.
// Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SNORT, "Snort", "{3}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                // An empty hand can be discarded too (ruling).
                Effect::EachPlayerMay {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::seq(vec![
                        Effect::Discard {
                            player: PlayerRef::EachWhoDoes,
                            count: None,
                        },
                        // Rule 101.2: not if an effect kept the cards in
                        // their hand.
                        Effect::ForEachPlayer {
                            players: PlayerRef::EachWhoDoes,
                            effect: Box::new(Effect::when(
                                Condition::All(vec![
                                    Condition::SamePlayer(
                                        PlayerRef::ThatPlayer,
                                        PlayerRef::EachOpponent,
                                    ),
                                    Condition::AmountEquals {
                                        amount: count(
                                            ObjectFilter::card_in_hand()
                                                .controlled_by_that_player(),
                                        ),
                                        n: 0,
                                    },
                                ]),
                                Effect::call_amount("opponent did", Amount::Fixed(1)),
                            )),
                        },
                        Effect::DrawCards {
                            player: PlayerRef::EachWhoDoes,
                            count: Amount::Fixed(5),
                        },
                    ])),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("opponent did"),
                        n: 1,
                    },
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: Amount::Fixed(5),
                    },
                ),
            ]),
        )
        .with_ability(Ability::flashback("{5}{R}"))
}
