use crate::ids::WINDSTORM;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Windstorm: Windstorm deals X damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WINDSTORM, "Windstorm", "{X}{G}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().with_keyword(Flying)),
            amount: Amount::X,
        },
    )
}
