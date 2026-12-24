use crate::ids::WHIPKEEPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Whipkeeper: {T}: This creature deals damage to target creature equal to the damage already dealt to it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHIPKEEPER, "Whipkeeper", "{2}{R}{R}", &["Dwarf"], 1, 1)
    // Dealt this turn, whatever was healed since.
    .with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::SumEvents { event: EventFilter::new(EventKind::DamageDealt).object(ObjectFilter::creature().with(Predicate::IsTarget(0))), window: Window::ThisTurn } }).with_text("{T}: This creature deals damage to target creature equal to the damage already dealt to it this turn."))
}
