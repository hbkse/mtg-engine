use crate::ids::HURLY_BURLY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hurly-Burly: Choose one —
// • Hurly-Burly deals 1 damage to each creature without flying.
// • Hurly-Burly deals 1 damage to each creature with flying.
pub fn card() -> CardDefinition {
    let to_each = |filter: ObjectFilter| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Each(filter),
        amount: Amount::Fixed(1),
    };
    CardDefinition::sorcery(HURLY_BURLY, "Hurly-Burly", "{1}{R}").modal(vec![
        (
            vec![],
            to_each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
        ),
        (
            vec![],
            to_each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
        ),
    ])
}
