use crate::ids::NEEDLE_STORM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Needle Storm: Needle Storm deals 4 damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NEEDLE_STORM, "Needle Storm", "{2}{G}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
            amount: Amount::Fixed(4),
        },
    )
}
