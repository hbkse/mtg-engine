use crate::helpers::*;
use crate::ids::CALL_FOR_UNITY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};

// Call for Unity: Revolt — At the beginning of your end step, if a permanent left the battlefield under your control this turn, put a unity counter on this enchantment.
// Creatures you control get +1/+1 for each unity counter on this enchantment.
pub fn card() -> CardDefinition {
    let unity = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("unity")),
    };
    CardDefinition::enchantment(CALL_FOR_UNITY, "Call for Unity", "{3}{W}{W}")
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                revolt(),
                vec![],
                put_counters(Objects::This, named("unity"), 1),
            )
            .with_text("Revolt — At the beginning of your end step, if a permanent left the battlefield under your control this turn, put a unity counter on this enchantment."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: unity(),
            toughness: unity(),
        }))
}
