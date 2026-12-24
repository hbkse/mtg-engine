use crate::helpers::*;
use crate::ids::TRAVELING_PLAGUE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, That};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Traveling Plague: Enchant creature
// At the beginning of each upkeep, put a plague counter on this Aura.
// Enchanted creature gets -1/-1 for each plague counter on this Aura.
// When enchanted creature leaves the battlefield, that creature's controller returns this Aura from its owner's graveyard to the battlefield.
pub fn card() -> CardDefinition {
    let plague = || named("plague");
    let per_counter = || {
        Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(plague()),
            }),
            -1,
        )
    };
    CardDefinition::aura(TRAVELING_PLAGUE, "Traveling Plague", "{3}{B}{B}", ObjectFilter::creature())
    .with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], put_counters(Objects::This, plague(), 1)).with_text("At the beginning of each upkeep, put a plague counter on this Aura."))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness { filter: ObjectFilter::attached(), power: per_counter(), toughness: per_counter() }))
    // "Its controller" is judged as it last existed (rule 603.10a); returned
    // under that player's control, who chooses what it enchants (303.4f).
    .with_ability(Ability::triggered(Trigger::leaves_battlefield(ObjectFilter::attached()), vec![], Effect::PutOntoBattlefield { what: Objects::This, owner_controls: false, tapped: false, counters: vec![], under: Some(PlayerRef::ControllerOf(That::Triggering)), attached_to: None }).with_text("When enchanted creature leaves the battlefield, that creature's controller returns this Aura from its owner's graveyard to the battlefield."))
}
