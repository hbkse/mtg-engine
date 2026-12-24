use crate::helpers::*;
use crate::ids::PASSIONATE_ARCHAEOLOGIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Passionate Archaeologist: Commander creatures you own have "Whenever you cast a spell from exile, this creature deals damage equal to that spell's mana value to target opponent."
pub fn card() -> CardDefinition {
    background(PASSIONATE_ARCHAEOLOGIST, "Passionate Archaeologist", "{1}{R}").with_ability(commander_creatures_have(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().cast_from(FilterZone::Exile)),
            vec![TargetSpec::opponent()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: that_spells_mana_value(),
            },
        )
        .with_text("Whenever you cast a spell from exile, this creature deals damage equal to that spell's mana value to target opponent."),
    ))
}
