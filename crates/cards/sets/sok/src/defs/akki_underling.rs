use crate::helpers::*;
use crate::ids::AKKI_UNDERLING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Akki Underling: As long as you have seven or more cards in hand, this creature gets +2/+1 and has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKKI_UNDERLING,
        "Akki Underling",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        1,
    )
    .with_ability(self_static(
        cards_in_hand_at_least(7),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(self_static(
        cards_in_hand_at_least(7),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
