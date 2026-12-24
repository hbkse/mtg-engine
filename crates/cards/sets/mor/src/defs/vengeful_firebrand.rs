use crate::helpers::*;
use crate::ids::VENGEFUL_FIREBRAND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vengeful Firebrand: This creature has haste as long as a Warrior card is in your graveyard.
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_FIREBRAND,
        "Vengeful Firebrand",
        "{3}{R}",
        &["Elemental", "Warrior"],
        5,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(
                ObjectFilter::card_in_graveyard()
                    .subtype("Warrior")
                    .you_own(),
            ),
            n: 1,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
