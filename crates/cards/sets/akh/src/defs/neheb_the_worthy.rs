use crate::helpers::*;
use crate::ids::NEHEB_THE_WORTHY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Neheb, the Worthy: First strike
// Other Minotaurs you control have first strike.
// As long as you have one or fewer cards in hand, Minotaurs you control get +2/+0.
// Whenever Neheb deals combat damage to a player, each player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEHEB_THE_WORTHY,
        "Neheb, the Worthy",
        "{1}{B}{R}",
        &["Minotaur", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Minotaur")
            .you_control()
            .other(),
        Keyword::FirstStrike,
    ))
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_hand().you_own()),
            n: 2,
        })),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::permanent().subtype("Minotaur").you_control(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            discard_for(1, PlayerRef::EachPlayer),
        )
        .with_text("Whenever Neheb deals combat damage to a player, each player discards a card."),
    )
}
