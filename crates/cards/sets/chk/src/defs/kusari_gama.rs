use crate::helpers::*;
use crate::ids::KUSARI_GAMA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;

// Kusari-Gama: Equipped creature has "{2}: This creature gets +1/+0 until end of turn."
// Whenever equipped creature deals damage to a blocking creature, this Equipment deals that much damage to each other creature defending player controls.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KUSARI_GAMA, "Kusari-Gama", "{3}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{3}"))
.with_ability(Ability::Static(StaticAbility::GrantAbility { filter: ObjectFilter::attached(), ability: Box::new(
    Ability::activated(vec![mana("{2}")], vec![], Effect::pump_self(1, 0)).with_text("{2}: This creature gets +1/+0 until end of turn.")) }))
.with_ability(Ability::triggered(
    Trigger::On(EventFilter::new(EventKind::DamageDealt).source(ObjectFilter::attached()).object(ObjectFilter::creature().is_blocking())), vec![],
    Effect::DealDamage { from: Objects::This, to: DamageTo::Each(ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer).other_than(Objects::Triggering)), amount: Amount::EventAmount }).with_text("Whenever equipped creature deals damage to a blocking creature, this Equipment deals that much damage to each other creature defending player controls."))
}
