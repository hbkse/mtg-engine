use crate::ids::SEISMIC_SHUDDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Seismic Shudder: Seismic Shudder deals 1 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEISMIC_SHUDDER, "Seismic Shudder", "{1}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
            amount: Amount::Fixed(1),
        },
    )
}
