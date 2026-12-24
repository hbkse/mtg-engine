use crate::ids::PREDATORY_NIGHTSTALKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Predatory Nightstalker: When this creature enters, you may have target opponent sacrifice a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PREDATORY_NIGHTSTALKER, "Predatory Nightstalker", "{3}{B}{B}", &["Nightstalker"], 3, 2).with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::opponent()], Effect::Optional { effect: Box::new(Effect::PlayerSacrifices { player: PlayerRef::Target(0), filter: ObjectFilter::creature(), count: Amount::Fixed(1) }) }).with_text("When this creature enters, you may have target opponent sacrifice a creature of their choice."))
}
