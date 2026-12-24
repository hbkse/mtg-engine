use crate::helpers::*;
use crate::ids::SWIMMER_IN_NIGHTMARES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Swimmer in Nightmares: This creature gets +3/+0 as long as there are ten or more cards in a single graveyard.
// This creature can't be blocked as long as you control an Ashiok planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWIMMER_IN_NIGHTMARES,
        "Swimmer in Nightmares",
        "{2}{U}",
        &["Nightmare", "Merfolk"],
        1,
        4,
    )
    .with_ability(Ability::as_long_as(
        Condition::ForAnyPlayer {
            players: PlayerRef::EachPlayer,
            condition: Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_graveyard().controlled_by(ControllerFilter::ThatPlayer),
                ),
                n: 10,
            }),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .subtype("Ashiok")
                .you_control(),
        ),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
