use crate::helpers::*;
use crate::ids::KRAKEN_OF_THE_STRAITS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kraken of the Straits: Creatures with power less than the number of Islands you control can't block this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAKEN_OF_THE_STRAITS,
        "Kraken of the Straits",
        "{5}{U}{U}",
        &["Kraken"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power_amount(
            Amount::Minus(
                Box::new(count(
                    ObjectFilter::permanent().subtype("Island").you_control(),
                )),
                Box::new(Amount::Fixed(1)),
            ),
        )),
    }))
}
