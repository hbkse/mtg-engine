use crate::helpers::*;
use crate::ids::KOSKUN_FALLS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Koskun Falls: At the beginning of your upkeep, sacrifice this enchantment unless you tap an untapped creature you control.
// Creatures can't attack you unless their controller pays {2} for each creature they control that's attacking you.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KOSKUN_FALLS,"Koskun Falls","{2}{B}{B}").with_supertype(Supertype::World)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::seq(vec![Effect::ChooseObjects { chooser: PlayerRef::Controller, filter: creatures_you_control().tapped(false), count: Amount::Fixed(1), add_to_chosen: false, per_type: false, up_to: true, together: vec![] }.named("chosen"), Effect::Tap(Objects::named("chosen")), Effect::when(Condition::AmountEquals { amount: Amount::Aggregate { over: Objects::named("chosen"), what: Aggregate::Count }, n: 0 }, Effect::sacrifice(Objects::This))])).with_text("At the beginning of your upkeep, sacrifice this enchantment unless you tap an untapped creature you control."))
.with_ability(Ability::Static(StaticAbility::cost_to_attack(ObjectFilter::creature(), Who::You, cost("{2}"))))
}
