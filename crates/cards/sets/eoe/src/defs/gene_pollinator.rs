use crate::helpers::*;
use crate::ids::GENE_POLLINATOR;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Gene Pollinator: {T}, Tap an untapped permanent you control: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENE_POLLINATOR,
        "Gene Pollinator",
        "{G}",
        &["Robot", "Insect"],
        1,
        2,
    )
    .also_type(Artifact)
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::tap_matching(ObjectFilter::permanent().you_control(), 1),
        ],
        Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        }),
    ))
}
