use crate::ids::UNCAGE_THE_MENAGERIE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Uncage the Menagerie: Search your library for up to X creature cards with different names that each have mana value X, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNCAGE_THE_MENAGERIE, "Uncage the Menagerie", "{X}{G}{G}").spell(
        vec![],
        Effect::Search {
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .mana_value_amount(Amount::X),
            max: Amount::X,
            together: vec![Together::DifferentNames],
            destination: CardDestination::Hand,
            shuffle: true,
        },
    )
}
