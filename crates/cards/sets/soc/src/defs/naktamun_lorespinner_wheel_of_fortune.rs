use crate::helpers::*;
use crate::ids::NAKTAMUN_LORESPINNER_WHEEL_OF_FORTUNE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Naktamun Lorespinner: At the beginning of your upkeep, if a player has one or fewer cards in hand, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Wheel of Fortune: Each player discards their hand, then draws seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAKTAMUN_LORESPINNER_WHEEL_OF_FORTUNE,
        "Naktamun Lorespinner",
        "{2}{R}",
        &["Jackal", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: Amount::CountPlayers {
                    players: PlayerRef::EachPlayer,
                    condition: Box::new(Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                        ),
                        n: 2,
                    }))),
                },
                n: 1,
            },
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("At the beginning of your upkeep, if a player has one or fewer cards in hand, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(
            NAKTAMUN_LORESPINNER_WHEEL_OF_FORTUNE,
            "Wheel of Fortune",
            "{2}{R}",
        )
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachPlayer,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(7),
                },
            ]),
        ),
    )
}
