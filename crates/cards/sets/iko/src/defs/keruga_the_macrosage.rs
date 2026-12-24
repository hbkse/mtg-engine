use crate::ids::KERUGA_THE_MACROSAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mechanics::companion::CompanionCondition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Keruga, the Macrosage: Companion — Your starting deck contains only cards with mana value 3 or greater and land cards. (If this card is your chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
// When Keruga enters, draw a card for each other permanent you control with mana value 3 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KERUGA_THE_MACROSAGE,
        "Keruga, the Macrosage",
        "{3}{G/U}{G/U}",
        &["Dinosaur", "Hippo"],
        5,
        4,
    )
    .legendary()
    .with_ability(Ability::companion(CompanionCondition::EachCard {
        cards: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
        must: ObjectFilter::in_zone(FilterZone::Any).min_mana_value(3),
    }))
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent().you_control().other().min_mana_value(3),
                ),
                what: Aggregate::Count,
            },
        })
        .with_text("When Keruga enters, draw a card for each other permanent you control with mana value 3 or greater."),
    )
}
