use crate::helpers::*;
use crate::ids::CHAMPION_OF_LAMBHOLT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Champion of Lambholt: Creatures with power less than this creature's power can't block creatures you control.
// Whenever another creature you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPION_OF_LAMBHOLT,
        "Champion of Lambholt",
        "{1}{G}{G}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power_amount(
            Amount::Minus(
                Box::new(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
                Box::new(Amount::Fixed(1)),
            ),
        )),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text(
            "Whenever another creature you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
