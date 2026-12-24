use crate::ids::ROUGH_TUMBLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rough // Tumble
// Rough ({1}{R}, Sorcery): Rough deals 2 damage to each creature without flying.
// Tumble ({5}{R}, Sorcery): Tumble deals 6 damage to each creature with flying.
pub fn card() -> CardDefinition {
    let id = ROUGH_TUMBLE;
    let each = |filter: ObjectFilter, n: i32| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Each(filter),
        amount: Amount::Fixed(n),
    };
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Rough", "{1}{R}").spell(
            vec![],
            each(ObjectFilter::creature().without_keyword(Keyword::Flying), 2),
        ),
        CardDefinition::sorcery(id, "Tumble", "{5}{R}").spell(
            vec![],
            each(ObjectFilter::creature().with_keyword(Keyword::Flying), 6),
        ),
    )
}
