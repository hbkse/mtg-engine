use crate::helpers::*;
use crate::ids::SENTINEL_SARAH_LYONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// Sentinel Sarah Lyons: Haste
// As long as an artifact entered the battlefield under your control this turn, creatures you control get +2/+2.
// Battalion — Whenever Sentinel Sarah Lyons and at least two other creatures attack, Sentinel Sarah Lyons deals damage equal to the number of artifacts you control to target player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SENTINEL_SARAH_LYONS, "Sentinel Sarah Lyons", "{3}{R}{W}", &["Human", "Knight"], 4, 4).legendary().with_keywords(&[Keyword::Haste]).with_ability(Ability::as_long_as(// Rule 110.2: under your control as it entered.
Condition::happened_this_turn(EventFilter::enters(ObjectFilter::permanent().with_type(CardType::Artifact)).by(Who::You)), StaticAbility::ModifyPowerToughness { filter: creatures_you_control(), power: Amount::Fixed(2), toughness: Amount::Fixed(2) })).with_ability(Ability::triggered(battalion(), vec![TargetSpec::player()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: artifacts_you_control() }).with_text("Battalion — Whenever Sentinel Sarah Lyons and at least two other creatures attack, Sentinel Sarah Lyons deals damage equal to the number of artifacts you control to target player."))
}
