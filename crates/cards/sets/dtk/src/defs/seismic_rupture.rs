use crate::ids::SEISMIC_RUPTURE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Seismic Rupture: Seismic Rupture deals 2 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEISMIC_RUPTURE, "Seismic Rupture", "{2}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().without_keyword(Flying)),
            amount: Amount::Fixed(2),
        },
    )
}
