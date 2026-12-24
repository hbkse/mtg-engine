use crate::helpers::ice_age::snow_land;
use crate::ids::WINTERS_NIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects, PlayerRef, That};

// Winter's Night: Whenever a player taps a snow land for mana, that player adds one mana of any type that land produced. That land doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WINTERS_NIGHT,"Winter's Night","{R}{G}{W}").with_supertype(Supertype::World)
.with_ability(
// Rule 605.1b: a triggered mana ability.
Ability::triggered(Trigger::TappedForMana(snow_land()), vec![], Effect::seq(vec![Effect::ForEachPlayer { players: PlayerRef::ControllerOf(That::Triggering), effect: Box::new(Effect::produce(ManaProduce::OneOfTypesProduced)) }, Effect::doesnt_untap_during_next_untap_step(Objects::Triggering, None)])).with_text("Whenever a player taps a snow land for mana, that player adds one mana of any type that land produced. That land doesn't untap during its controller's next untap step."))
}
