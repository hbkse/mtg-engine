use crate::helpers::ice_age::snow;
use crate::helpers::*;
use crate::ids::GARGANTUAN_GORILLA;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gargantuan Gorilla: At the beginning of your upkeep, you may sacrifice a Forest. If you sacrifice a snow Forest this way, this creature gains trample until end of turn. If you don't sacrifice a Forest, sacrifice this creature and it deals 7 damage to you.
// {T}: This creature deals damage equal to its power to another target creature. That creature deals damage equal to its power to this creature.
pub fn card() -> CardDefinition {
    let power = |of: Objects| Amount::Quantity {
        of,
        what: Quantity::Power,
    };
    CardDefinition::creature(GARGANTUAN_GORILLA,"Gargantuan Gorilla","{4}{G}{G}{G}",&["Ape"],7,7)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Sacrifice { filter: ObjectFilter::permanent().subtype("Forest") }, then: Some(Box::new(Effect::when(Condition::Matches { what: Objects::named("paid"), filter: snow("Forest") }, Effect::gain_keyword(Objects::This, Keyword::Trample)))), otherwise: Some(Box::new(Effect::seq(vec![Effect::sacrifice(Objects::This), Effect::damage(7, DamageTo::Players(PlayerRef::Controller))]))) }).with_text("At the beginning of your upkeep, you may sacrifice a Forest. If you sacrifice a snow Forest this way, this creature gains trample until end of turn. If you don't sacrifice a Forest, sacrifice this creature and it deals 7 damage to you."))
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().other())], Effect::seq(vec![Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: power(Objects::This) }, Effect::DealDamage { from: Objects::Target(0), to: DamageTo::Each(ObjectFilter::attached_self()), amount: power(Objects::Target(0)) }])).with_text("{T}: This creature deals damage equal to its power to another target creature. That creature deals damage equal to its power to this creature."))
}
