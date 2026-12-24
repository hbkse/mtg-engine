use crate::helpers::*;
use crate::ids::SAGITTARS_VOLLEY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sagittars' Volley: Destroy target creature with flying. Sagittars' Volley deals 1 damage to each creature with flying your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAGITTARS_VOLLEY, "Sagittars' Volley", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(opponents_creatures().with_keyword(Keyword::Flying)),
                amount: Amount::Fixed(1),
            },
        ]),
    )
}
