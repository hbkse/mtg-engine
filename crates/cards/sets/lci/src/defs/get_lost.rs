use crate::helpers::*;
use crate::ids::GET_LOST;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Get Lost: Destroy target creature, enchantment, or planeswalker. Its controller creates two Map tokens. (They're artifacts with "{1}, {T}, Sacrifice this token: Target creature you control explores. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(GET_LOST, "Get Lost", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Creature,
            CardType::Enchantment,
            CardType::Planeswalker,
        ]))],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens_for(
                PlayerRef::ControllerOfTarget(0),
                token("lci", token_ids::MAP),
                Amount::Fixed(2),
            ),
        ]),
    )
}
