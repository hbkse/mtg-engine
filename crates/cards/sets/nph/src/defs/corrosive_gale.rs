use crate::ids::CORROSIVE_GALE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Corrosive Gale: ({G/P} can be paid with either {G} or 2 life.)
// Corrosive Gale deals X damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CORROSIVE_GALE, "Corrosive Gale", "{X}{G/P}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
            amount: Amount::X,
        },
    )
}
