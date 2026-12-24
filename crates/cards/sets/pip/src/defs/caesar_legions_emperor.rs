use crate::helpers::*;
use crate::ids::CAESAR_LEGIONS_EMPEROR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Caesar, Legion's Emperor: Whenever you attack, you may sacrifice another creature. When you do, choose two —
// • Create two 1/1 red and white Soldier creature tokens with haste that are tapped and attacking.
// • You draw a card and you lose 1 life.
// • Caesar deals damage equal to the number of creature tokens you control to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAESAR_LEGIONS_EMPEROR, "Caesar, Legion's Emperor", "{1}{R}{W}{B}", &["Human", "Soldier"], 4, 4).legendary().with_ability(Ability::triggered(Trigger::attack(Who::You, 1), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Sacrifice { filter: ObjectFilter::creature().other() },
 // Rules 603.12 / 700.2: a modal reflexive trigger.
 then: Some(Box::new(Effect::reflexive_modal(vec![
  (vec![], Effect::seq(vec![Effect::create_tokens(token("pip", token_ids::SOLDIER_1_1_WHITE_RED_HASTE), 2).tokens_tapped().named("created"), // Rule 508.4: never declared as attackers.
   Effect::PutIntoCombatAttacking(Objects::named("created"))])),
  (vec![], Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)])),
  (vec![TargetSpec::opponent()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: count(creatures_you_control().token(true)) }),
 ], Amount::Fixed(2), false))), otherwise: None }).with_text("Whenever you attack, you may sacrifice another creature. When you do, choose two —\n• Create two 1/1 red and white Soldier creature tokens with haste that are tapped and attacking.\n• You draw a card and you lose 1 life.\n• Caesar deals damage equal to the number of creature tokens you control to target opponent."))
}
