use crate::helpers::ice_age::unless_pays;
use crate::ids::MINION_OF_TEVESH_SZAT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Minion of Tevesh Szat: At the beginning of your upkeep, this creature deals 2 damage to you unless you pay {B}{B}.
// {T}: Target creature gets +3/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINION_OF_TEVESH_SZAT,"Minion of Tevesh Szat","{4}{B}{B}{B}",&["Demon","Minion"],4,4)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], unless_pays(PlayerRef::Controller, "{B}{B}", Effect::damage(2, DamageTo::Players(PlayerRef::Controller)))).with_text("At the beginning of your upkeep, this creature deals 2 damage to you unless you pay {B}{B}."))
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature()], Effect::pump(Objects::Target(0), 3, -2)).with_text("{T}: Target creature gets +3/-2 until end of turn."))
}
