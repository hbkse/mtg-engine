use crate::ids::AGGRESSION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Aggression: Enchant non-Wall creature
// Enchanted creature has first strike and trample.
// At the beginning of the end step of enchanted creature's controller, destroy that creature if it didn't attack this turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(AGGRESSION,"Aggression","{2}{R}",ObjectFilter::creature().not_subtype("Wall"))
.with_ability(Ability::Static(StaticAbility::GrantAbility { filter: ObjectFilter::attached(), ability: Box::new(Ability::Keyword(Keyword::FirstStrike)) }))
.with_ability(Ability::Static(StaticAbility::GrantAbility { filter: ObjectFilter::attached(), ability: Box::new(Ability::Keyword(Keyword::Trample)) }))
.with_ability(Ability::triggered(Trigger::step_begins_of(Step::End, PlayerRef::ControllerOfAttached), vec![], Effect::when(Condition::Matches { what: Objects::Triggering, filter: ObjectFilter::permanent().with(Predicate::Not(Box::new(Predicate::AttackedThisTurn))) }, Effect::Destroy(Objects::Triggering))).with_text("At the beginning of the end step of enchanted creature's controller, destroy that creature if it didn't attack this turn."))
}
