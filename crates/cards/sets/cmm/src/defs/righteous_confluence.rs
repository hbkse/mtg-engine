use crate::helpers::*;
use crate::ids::RIGHTEOUS_CONFLUENCE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Righteous Confluence: Choose three. You may choose the same mode more than once.
// • Create a 2/2 white Knight creature token with vigilance.
// • Exile target enchantment.
// • You gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIGHTEOUS_CONFLUENCE, "Righteous Confluence", "{3}{W}{W}").modal_choose(
        3,
        true,
        vec![
            (
                vec![],
                Effect::create_tokens(token("c15", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 1),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::exile(Objects::Target(0)),
            ),
            (vec![], Effect::gain_life(5)),
        ],
    )
}
