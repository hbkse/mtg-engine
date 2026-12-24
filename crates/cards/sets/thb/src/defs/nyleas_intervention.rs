use crate::ids::NYLEAS_INTERVENTION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Nylea's Intervention: Choose one —
// • Search your library for up to X land cards, reveal them, put them into your hand, then shuffle.
// • Nylea's Intervention deals twice X damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NYLEAS_INTERVENTION, "Nylea's Intervention", "{X}{G}{G}").modal(vec![
        (
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                max: Amount::X,
                together: vec![],
                destination: CardDestination::Hand,
            },
        ),
        (
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                amount: Amount::Scaled(Box::new(Amount::X), 2),
            },
        ),
    ])
}
