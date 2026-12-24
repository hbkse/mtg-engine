use crate::helpers::*;
use crate::ids::BOROS_ELITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Boros Elite: Battalion — Whenever this creature and at least two other creatures attack, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOROS_ELITE, "Boros Elite", "{W}", &["Human", "Soldier"], 1, 1)
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(battalion(), vec![], Effect::Pump { what: Objects::This, power: Amount::Fixed(2), toughness: Amount::Fixed(2) })
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, this creature gets +2/+2 until end of turn."),
    )
}
