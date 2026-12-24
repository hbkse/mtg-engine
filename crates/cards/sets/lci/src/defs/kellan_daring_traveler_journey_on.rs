use crate::helpers::*;
use crate::ids::KELLAN_DARING_TRAVELER_JOURNEY_ON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kellan, Daring Traveler: Whenever Kellan attacks, reveal the top card of your library. If it's a creature card with mana value 3 or less, put it into your hand. Otherwise, you may put it into your graveyard.
// // Journey On: Create X Map tokens, where X is one plus the number of opponents who control an artifact. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        KELLAN_DARING_TRAVELER_JOURNEY_ON,
        "Kellan, Daring Traveler",
        "{1}{W}",
        &["Human", "Faerie", "Scout"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .max_mana_value(3),
                    },
                    Effect::ReturnToHand(top()),
                    // A move, not a mill (701.17a).
                    Effect::Optional {
                        effect: Box::new(Effect::PutIntoGraveyard(top())),
                    },
                ),
            ]),
        )
        .with_text("Whenever Kellan attacks, reveal the top card of your library. If it's a creature card with mana value 3 or less, put it into your hand. Otherwise, you may put it into your graveyard."),
    )
    .with_adventure(
        CardDefinition::sorcery(KELLAN_DARING_TRAVELER_JOURNEY_ON, "Journey On", "{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                create_maps(Amount::Plus(
                    Box::new(Amount::CountPlayers {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::AmountAtLeast {
                            amount: count(
                                ObjectFilter::permanent()
                                    .with_type(CardType::Artifact)
                                    .controlled_by_that_player(),
                            ),
                            n: 1,
                        }),
                    }),
                    1,
                )),
            ),
    )
}
