use crate::helpers::*;
use crate::ids::WARMIND_INFANTRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Warmind Infantry: Battalion — Whenever this creature and at least two other creatures attack, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARMIND_INFANTRY, "Warmind Infantry", "{2}{R}", &["Elemental", "Soldier"], 2, 3)
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(battalion(), vec![], Effect::Pump { what: Objects::This, power: Amount::Fixed(2), toughness: Amount::Fixed(0) })
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, this creature gets +2/+0 until end of turn."),
    )
}
