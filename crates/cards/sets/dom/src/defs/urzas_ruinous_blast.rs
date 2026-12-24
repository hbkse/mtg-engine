use crate::ids::URZAS_RUINOUS_BLAST;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Urza's Ruinous Blast: (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.) Exile all nonland permanents that aren't legendary.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(URZAS_RUINOUS_BLAST, "Urza's Ruinous Blast", "{4}{W}")
        .legendary()
        .spell(
            vec![],
            Effect::Exile {
                what: Objects::Matching(
                    ObjectFilter::permanent()
                        .not_type(CardType::Land)
                        .not_supertype(Supertype::Legendary),
                ),
                until_source_leaves: false,
            },
        )
}
