use crate::helpers::*;
use crate::ids::BOSH_IRON_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Bosh, Iron Golem: Trample
// {3}{R}, Sacrifice an artifact: Bosh deals damage equal to the sacrificed artifact's mana value to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOSH_IRON_GOLEM, "Bosh, Iron Golem", "{8}", &["Golem"], 6, 7)
.also_type(CardType::Artifact)
.legendary()
.with_keywords(&[Keyword::Trample])
.with_ability(Ability::activated(vec![mana("{3}{R}"), Cost::SacrificeMatching(artifact().you_control())], vec![TargetSpec::any_target()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::Quantity { of: Objects::PermanentsPaidForCost, what: Quantity::ManaValue } }).with_text("{3}{R}, Sacrifice an artifact: Bosh deals damage equal to the sacrificed artifact's mana value to any target."))
}
