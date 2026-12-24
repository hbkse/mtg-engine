use crate::helpers::*;
use crate::ids::SYCORAX_COMMANDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Sycorax Commander: First strike, haste
// Sanctified Rules of Combat — When this creature enters, each opponent faces a villainous choice — That opponent discards all the cards in their hand, then draws that many cards minus one, or this creature deals damage to that player equal to the number of cards in their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SYCORAX_COMMANDER, "Sycorax Commander", "{2}{B}{R}", &["Alien", "Soldier"], 4, 2)
        .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
        .with_ability(
            Ability::when_enters(Effect::faces_villainous_choice(
                PlayerRef::EachOpponent,
                [
                    (
                        "That opponent discards all the cards in their hand, then draws that many cards minus one",
                        Effect::seq(vec![
                            Effect::Discard {
                                player: PlayerRef::ThatPlayer,
                                count: None,
                            }
                            .named("discarded"),
                            Effect::DrawCards {
                                player: PlayerRef::ThatPlayer,
                                count: Amount::Plus(Box::new(Amount::named("discarded")), -1),
                            },
                        ]),
                    ),
                    (
                        "This creature deals damage to that player equal to the number of cards in their hand",
                        Effect::DealDamage {
 from: Objects::This,
                            to: DamageTo::Players(PlayerRef::ThatPlayer),
                            amount: count(
                                ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                            ),
                        },
                    ),
                ],
            ))
            .with_text("Sanctified Rules of Combat — When this creature enters, each opponent faces a villainous choice — That opponent discards all the cards in their hand, then draws that many cards minus one, or this creature deals damage to that player equal to the number of cards in their hand."),
        )
}
