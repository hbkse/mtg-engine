use crate::helpers::*;
use crate::ids::RADIANT_FLAMES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Radiant Flames: Converge — Radiant Flames deals X damage to each creature, where X is the number of colors of mana spent to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RADIANT_FLAMES, "Radiant Flames", "{2}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: colors_spent(),
        },
    )
}
