use crate::helpers::*;
use crate::ids::NAV_SQUAD_COMMANDOS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Nav Squad Commandos: Battalion — Whenever this creature and at least two other creatures attack, this creature gets +1/+1 until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NAV_SQUAD_COMMANDOS, "Nav Squad Commandos", "{4}{W}", &["Human", "Soldier"], 3, 5)
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(battalion(), vec![], Effect::seq(vec![Effect::Pump { what: Objects::This, power: Amount::Fixed(1), toughness: Amount::Fixed(1) }, Effect::Untap(Objects::This)]))
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, this creature gets +1/+1 until end of turn. Untap it."),
    )
}
