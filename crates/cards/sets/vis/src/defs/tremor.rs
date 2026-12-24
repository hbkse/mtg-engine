use crate::ids::TREMOR;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tremor: Tremor deals 1 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TREMOR, "Tremor", "{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().without_keyword(Flying)),
            amount: Amount::Fixed(1),
        },
    )
}
