use crate::ids::KROXA_TITAN_OF_DEATHS_HUNGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kroxa, Titan of Death's Hunger: When Kroxa enters, sacrifice it unless it escaped.
// Whenever Kroxa enters or attacks, each opponent discards a card, then each opponent who didn't discard a nonland card this way loses 3 life.
// Escape—{B}{B}{R}{R}, Exile five other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROXA_TITAN_OF_DEATHS_HUNGER,
        "Kroxa, Titan of Death's Hunger",
        "{B}{R}",
        &["Elder", "Giant"],
        6,
        6,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::when(
            Condition::Not(Box::new(Condition::escaped())),
            Effect::sacrifice(Objects::This),
        ))
        .with_text("When Kroxa enters, sacrifice it unless it escaped."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::ThatPlayer,
                        count: Some(Amount::Fixed(1)),
                    }.named("discarded"),
                    Effect::when(
                        Condition::Not(Box::new(Condition::Matches {
                            what: Objects::named("discarded"),
                            filter: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                        })),
                        Effect::LoseLife {
                            player: PlayerRef::ThatPlayer,
                            amount: Amount::Fixed(3),
                        },
                    ),
                ])),
            },
        )
        .with_text("Whenever Kroxa enters or attacks, each opponent discards a card, then each opponent who didn't discard a nonland card this way loses 3 life."),
    )
    .with_ability(Ability::escape("{B}{B}{R}{R}", 5))
}
