use crate::helpers::*;
use crate::ids::DRACO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Draco: Domain — This spell costs {2} less to cast for each basic land type among lands you control.
// Flying
// Domain — At the beginning of your upkeep, sacrifice this creature unless you pay {10}. This cost is reduced by {2} for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    let less = || Amount::Scaled(Box::new(domain()), 2);
    CardDefinition::creature(DRACO, "Draco", "{16}", &["Dragon"], 9, 9)
.also_type(CardType::Artifact)
.with_ability(Ability::CostsLessBy(less()))
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(
    Trigger::your_upkeep(),
    vec![],
    Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::ManaAmount { amount: Amount::Minus(Box::new(Amount::Fixed(10)), Box::new(less())) },
        then: None,
        otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
    },
).with_text("Domain — At the beginning of your upkeep, sacrifice this creature unless you pay {10}. This cost is reduced by {2} for each basic land type among lands you control."))
}
