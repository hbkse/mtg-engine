use crate::helpers::*;
use crate::ids::FELL_THE_PHEASANT;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fell the Pheasant: Fell the Pheasant deals 5 damage to target creature with flying. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(FELL_THE_PHEASANT, "Fell the Pheasant", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        )],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: mtg_engine_core::effect::Amount::Fixed(5),
            },
            Effect::create_tokens(token("eld", token_ids::FOOD), 1),
        ]),
    )
}
