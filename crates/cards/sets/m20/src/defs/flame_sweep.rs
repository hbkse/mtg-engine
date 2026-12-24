use crate::helpers::*;
use crate::ids::FLAME_SWEEP;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Flame Sweep: Flame Sweep deals 2 damage to each creature except for creatures you control with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLAME_SWEEP, "Flame Sweep", "{2}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(
                ObjectFilter::creature().except(creatures_you_control().with_keyword(Flying)),
            ),
            amount: Amount::Fixed(2),
        },
    )
}
