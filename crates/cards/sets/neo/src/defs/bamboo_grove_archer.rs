use crate::helpers::*;
use crate::ids::BAMBOO_GROVE_ARCHER;
use mtg_engine_core::ability::{
    Ability, Cost,
    Keyword::{Defender, Reach},
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bamboo Grove Archer: Defender, reach
// Channel — {4}{G}, Discard this card: Destroy target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BAMBOO_GROVE_ARCHER,
        "Bamboo Grove Archer",
        "{1}{G}",
        &["Snake", "Archer"],
        3,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Defender, Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}"), Cost::DiscardThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(mtg_engine_core::ability::Keyword::Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Channel — {4}{G}, Discard this card: Destroy target creature with flying."),
    )
}
