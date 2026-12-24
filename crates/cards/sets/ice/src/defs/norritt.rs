use crate::helpers::ice_age::only_if;
use crate::helpers::*;
use crate::ids::NORRITT;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Norritt: {T}: Untap target blue creature.
// {T}: Choose target non-Wall creature the active player has controlled continuously since the beginning of the turn. That creature attacks this turn if able. Destroy it at the beginning of the next end step if it didn't attack this turn. Activate only before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NORRITT,"Norritt","{3}{B}",&["Imp"],1,1)
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().color(Color::Blue))], Effect::Untap(Objects::Target(0))).with_text("{T}: Untap target blue creature."))
.with_ability(
// Rules 302.6 / 506.8a / 508.1d.
only_if(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().not_subtype("Wall").controlled_by(ControllerFilter::ActivePlayer).controlled_since_turn_began(true))], Effect::seq(vec![Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()), at_next_end_step(Effect::when(Condition::Matches { what: Objects::Target(0), filter: ObjectFilter::permanent().with(Predicate::Not(Box::new(Predicate::AttackedThisTurn))) }, Effect::Destroy(Objects::Target(0))))])), Condition::BeforeAttackersDeclared).with_text("{T}: Choose target non-Wall creature the active player has controlled continuously since the beginning of the turn. That creature attacks this turn if able. Destroy it at the beginning of the next end step if it didn't attack this turn. Activate only before attackers are declared."))
}
