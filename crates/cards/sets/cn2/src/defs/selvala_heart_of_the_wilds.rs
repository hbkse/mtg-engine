use crate::helpers::*;
use crate::ids::SELVALA_HEART_OF_THE_WILDS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, ManaProduce, Objects, PlayerRef, Quantity, That,
};
use mtg_engine_core::target::ObjectFilter;

// Selvala, Heart of the Wilds: Whenever another creature enters, its controller may draw a card if its power is greater than each other creature's power.
// {G}, {T}: Add X mana in any combination of colors, where X is the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELVALA_HEART_OF_THE_WILDS,
        "Selvala, Heart of the Wilds",
        "{1}{G}{G}",
        &["Elf", "Scout"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            // Its power as it resolves, or as it last existed (rule 608.2h),
            // against each other creature's then: a tie isn't greater.
            Effect::when(
                Condition::AmountEquals {
                    amount: count(
                        ObjectFilter::creature()
                            .other_than(Objects::Triggering)
                            .min_power_amount(Amount::Quantity {
                                of: Objects::Triggering,
                                what: Quantity::Power,
                            }),
                    ),
                    n: 0,
                },
                Effect::performed_by(
                    PlayerRef::ControllerOf(That::Triggering),
                    may(Effect::DrawCards {
                        player: PlayerRef::ControllerOf(That::Triggering),
                        count: Amount::Fixed(1),
                    }),
                ),
            ),
        )
        .with_text("Whenever another creature enters, its controller may draw a card if its power is greater than each other creature's power."),
    )
    .with_ability(
        Ability::mana_ability(
            vec![mana("{G}"), Cost::Tap],
            Effect::produce(ManaProduce::AnyCombination {
                count: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestPower,
                },
                options: all_colors(),
                colors_of: None,
            }),
        )
        .with_text("{G}, {T}: Add X mana in any combination of colors, where X is the greatest power among creatures you control."),
    )
}
