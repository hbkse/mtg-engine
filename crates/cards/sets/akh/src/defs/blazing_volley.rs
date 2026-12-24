use crate::helpers::*;
use crate::ids::BLAZING_VOLLEY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Blazing Volley: Blazing Volley deals 1 damage to each creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLAZING_VOLLEY, "Blazing Volley", "{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(opponents_creatures()),
            amount: Amount::Fixed(1),
        },
    )
}
