use crate::ids::WEI_ASSASSINS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wei Assassins: When this creature enters, target opponent chooses a creature they control. Destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WEI_ASSASSINS, "Wei Assassins", "{3}{B}{B}", &["Human", "Soldier", "Assassin"], 3, 2).with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::opponent()], Effect::seq(vec![Effect::choose_objects(PlayerRef::Target(0), ObjectFilter::creature().controlled_by_target(0), 1).named("chosen"), Effect::Destroy(Objects::named("chosen"))])).with_text("When this creature enters, target opponent chooses a creature they control. Destroy that creature."))
}
