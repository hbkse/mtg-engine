use crate::helpers::*;
use crate::ids::TAKKLEMAGGOT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Takklemaggot: Enchant creature
// At the beginning of the upkeep of enchanted creature's controller, put a -0/-1 counter on that creature.
// When enchanted creature dies, that creature's controller chooses a creature that this card could enchant. If the player does, return this card to the battlefield under your control attached to that creature. If they don't, return this card to the battlefield under your control as a non-Aura enchantment. It loses "enchant creature" and gains "At the beginning of that player's upkeep, this enchantment deals 1 damage to that player."
pub fn card() -> CardDefinition {
    let back = |attached_to| Effect::PutOntoBattlefield {
        what: Objects::This,
        owner_controls: false,
        tapped: false,
        counters: vec![],
        under: None,
        attached_to,
    };
    let upkeep = Ability::triggered(
        Trigger::step_begins_of(Step::Upkeep, PlayerRef::ChosenPlayer),
        vec![],
        Effect::damage(1, PlayerRef::ChosenPlayer),
    )
    .with_text(
        "At the beginning of that player's upkeep, this enchantment deals 1 damage to that player.",
    );
    CardDefinition::aura(TAKKLEMAGGOT, "Takklemaggot", "{2}{B}{B}", ObjectFilter::creature()) .with_ability(Ability::triggered(Trigger::On(EventFilter::new(EventKind::StepBegan).with(EventPredicate::Step(Step::Upkeep)).with(EventPredicate::PlayerIs(PlayerRef::ControllerOfAttached))), vec![], put_counters(Objects::Attached, CounterKind::power_toughness(0,-1), 1)).with_text("At the beginning of the upkeep of enchanted creature's controller, put a -0/-1 counter on that creature."))
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::attached()), vec![], Effect::seq(vec![Effect::choose_objects(PlayerRef::ControllerOf(That::Triggering), ObjectFilter::creature().attachable_by_all(Objects::This), 1).named("chosen"), Effect::if_else(Condition::Matches{what:Objects::named("chosen"), filter:ObjectFilter::in_zone(FilterZone::Any)}, back(Some(Objects::named("chosen"))), Effect::seq(vec![Effect::EntersWith{what:Objects::This, changes:CharacteristicChanges {lose_subtypes:vec!["Aura".into()], lose_abilities:vec![Ability::Enchant(ObjectFilter::creature())], add_abilities:vec![upkeep], ..Default::default()}}, back(None).named("returned"), Effect::RemembersPlayer{what:Objects::named("returned"), player:PlayerRef::ControllerOf(That::Triggering)}]))])).with_text("When enchanted creature dies, that creature's controller chooses a creature that this card could enchant. If the player does, return this card to the battlefield under your control attached to that creature. If they don't, return this card to the battlefield under your control as a non-Aura enchantment. It loses \"enchant creature\" and gains \"At the beginning of that player's upkeep, this enchantment deals 1 damage to that player.\""))
}
