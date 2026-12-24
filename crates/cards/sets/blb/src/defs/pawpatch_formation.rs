use crate::helpers::*;
use crate::ids::PAWPATCH_FORMATION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pawpatch Formation: Choose one —
// • Destroy target creature with flying.
// • Destroy target enchantment.
// • Draw a card. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(PAWPATCH_FORMATION, "Pawpatch Formation", "{1}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (vec![], Effect::seq(vec![Effect::draw(1), create_food()])),
    ])
}
