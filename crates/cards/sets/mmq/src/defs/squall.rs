use crate::ids::SQUALL;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Squall: Squall deals 2 damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SQUALL, "Squall", "{2}{G}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().with_keyword(Flying)),
            amount: Amount::Fixed(2),
        },
    )
}
