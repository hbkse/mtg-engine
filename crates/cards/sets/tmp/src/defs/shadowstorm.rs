use crate::ids::SHADOWSTORM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shadowstorm: Shadowstorm deals 2 damage to each creature with shadow.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHADOWSTORM, "Shadowstorm", "{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Shadow)),
            amount: Amount::Fixed(2),
        },
    )
}
