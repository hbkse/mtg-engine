use crate::ids::RONIN_CLIFFRIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;

// Ronin Cliffrider: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// Whenever this creature attacks, you may have it deal 1 damage to each creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RONIN_CLIFFRIDER, "Ronin Cliffrider", "{3}{R}{R}", &["Human", "Samurai"], 2, 2)
.with_ability(Ability::bushido(1))
.with_ability(Ability::when_attacks(Effect::Optional { effect: Box::new(Effect::DealDamage { from: Objects::This, to: DamageTo::Each(ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer)), amount: Amount::Fixed(1) }) }).with_text("Whenever this creature attacks, you may have it deal 1 damage to each creature defending player controls."))
}
