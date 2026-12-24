use crate::ids::ALL_IS_DUST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// All Is Dust: Each player sacrifices all permanents they control that are one or more colors.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ALL_IS_DUST, "All Is Dust", "{7}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Eldrazi"])
        .spell(
            vec![],
            // Rule 701.21a: each player sacrifices the ones they control.
            Effect::sacrifice_by(
                Objects::Matching(ObjectFilter::permanent().with(Predicate::ColorCount {
                    min: Some(1),
                    max: None,
                })),
                PlayerRef::EachPlayer,
            ),
        )
}
