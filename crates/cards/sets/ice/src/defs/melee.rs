use crate::ids::MELEE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Melee: Cast this spell only during combat on your turn before blockers are declared.
// You choose which creatures block this combat and how those creatures block.
// Whenever a creature attacks and isn't blocked this combat, untap it and remove it from combat.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MELEE,"Melee","{4}{R}")
.with_ability(Ability::CastOnly(Condition::All(vec![Condition::YourTurn, Condition::DuringCombat { before_blockers: true }])))
.spell(
// Rule 509.1: you declare the defending player's blockers.
vec![], Effect::UntilEndOfCombat(Box::new(Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::ChoosesOpponentsBlocks), Ability::triggered(Trigger::AttacksAndIsntBlocked(ObjectFilter::creature()), vec![], Effect::seq(vec![Effect::Untap(Objects::Triggering), Effect::RemoveFromCombat(Objects::Triggering)])).with_text("Whenever a creature attacks and isn't blocked this combat, untap it and remove it from combat.")]))))
}
