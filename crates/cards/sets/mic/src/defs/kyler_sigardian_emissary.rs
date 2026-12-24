use crate::helpers::*;
use crate::ids::KYLER_SIGARDIAN_EMISSARY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Kyler, Sigardian Emissary: Whenever another Human you control enters, put a +1/+1 counter on Kyler.
// Other Humans you control get +1/+1 for each counter on Kyler.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KYLER_SIGARDIAN_EMISSARY,
        "Kyler, Sigardian Emissary",
        "{3}{G}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Human")
                    .you_control()
                    .other(),
            ),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever another Human you control enters, put a +1/+1 counter on Kyler."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::permanent()
            .subtype("Human")
            .you_control()
            .other(),
        power: Amount::Quantity {
            of: Objects::This,
            what: Quantity::TotalCounters,
        },
        toughness: Amount::Quantity {
            of: Objects::This,
            what: Quantity::TotalCounters,
        },
    }))
}
