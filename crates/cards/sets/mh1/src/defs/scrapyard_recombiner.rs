use crate::ids::SCRAPYARD_RECOMBINER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scrapyard Recombiner: Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
// {T}, Sacrifice an artifact: Search your library for a Construct card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCRAPYARD_RECOMBINER, "Scrapyard Recombiner", "{3}", &["Construct"], 0, 0)
    .also_type(CardType::Artifact)
    .modular(2)
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Construct"),
                1,
                CardDestination::Hand,
            ),
        )
        .with_text("{T}, Sacrifice an artifact: Search your library for a Construct card, reveal it, put it into your hand, then shuffle."),
    )
}
