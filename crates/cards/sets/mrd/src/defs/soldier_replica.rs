use crate::helpers::*;
use crate::ids::SOLDIER_REPLICA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Soldier Replica: {1}{W}, Sacrifice this creature: It deals 3 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOLDIER_REPLICA, "Soldier Replica", "{3}", &["Soldier"], 1, 3)
.also_type(CardType::Artifact)
.with_ability(Ability::activated(vec![mana("{1}{W}"), Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
                ObjectFilter::creature().attacking(),
                ObjectFilter::creature().is_blocking(),
            ]))], Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(3),
            }).with_text("{1}{W}, Sacrifice this creature: It deals 3 damage to target attacking or blocking creature."))
}
