use crate::helpers::*;
use crate::ids::DREAD_WIGHT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Dread Wight: At end of combat, put a paralyzation counter on each creature blocking or blocked by this creature and tap those creatures. Each of those creatures doesn't untap during its controller's untap step for as long as it has a paralyzation counter on it. Each of those creatures gains "{4}: Remove a paralyzation counter from this creature."
pub fn card() -> CardDefinition {
    let counter = || named("paralyzation");
    let those = || Objects::named("those");
    CardDefinition::creature(DREAD_WIGHT,"Dread Wight","{3}{B}{B}",&["Zombie"],3,4)
.with_ability(Ability::triggered(Trigger::step_begins(Step::EndOfCombat, Who::Any), vec![], Effect::seq(vec![Effect::call("those", Objects::Matching(ObjectFilter::creature().in_combat_with_source())), put_counters(those(), counter(), 1), Effect::Tap(those()), Effect::ForEachObject { what: those(), effect: Box::new(Effect::doesnt_untap_for_as_long_as(Objects::Affected, Objects::Affected, ObjectFilter::permanent().with_counter(counter()))) }, Effect::Continuous { what: those(), kind: ContinuousEffectKind::GainAbility(Box::new(Ability::activated(vec![mana("{4}")], vec![], Effect::RemoveCounters { from: Objects::This, counter: counter(), count: Amount::Fixed(1) }).with_text("{4}: Remove a paralyzation counter from this creature."))), until_end_of_turn: false }])).with_text("At end of combat, put a paralyzation counter on each creature blocking or blocked by this creature and tap those creatures. Each of those creatures doesn't untap during its controller's untap step for as long as it has a paralyzation counter on it. Each of those creatures gains \"{4}: Remove a paralyzation counter from this creature.\""))
}
