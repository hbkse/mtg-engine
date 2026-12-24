use crate::helpers::*;
use crate::ids::GENESIS_EFFECT;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Genesis Effect: Genesis Effect deals 6 damage to target creature. Destroy target land you control. Create a tapped Planet land token named New Planet with "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::instant(GENESIS_EFFECT, "Genesis Effect", "{4}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )
            .separate_word(),
        ],
        Effect::seq(vec![
            Effect::damage(6, 0),
            Effect::Destroy(Objects::Target(1)),
            Effect::create_tokens(token("trk", token_ids::NEW_PLANET), 1).tokens_tapped(),
        ]),
    )
}
