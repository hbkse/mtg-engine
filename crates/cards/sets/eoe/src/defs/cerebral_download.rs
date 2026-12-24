use crate::ids::CEREBRAL_DOWNLOAD;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cerebral Download: Surveil X, where X is the number of artifacts you control. Then draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CEREBRAL_DOWNLOAD, "Cerebral Download", "{4}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Surveil(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
                what: Aggregate::Count,
            }),
            Effect::draw(3),
        ]),
    )
}
