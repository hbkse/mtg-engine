use crate::helpers::*;
use crate::ids::FOREBODING_FRUIT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Foreboding Fruit: Target player draws two cards and loses 2 life.
// Adamant — If at least three black mana was spent to cast this spell, create a Food token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FOREBODING_FRUIT, "Foreboding Fruit", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            lose(2, PlayerRef::Target(0)),
            Effect::when(
                adamant(ManaType::Black),
                Effect::create_tokens(token("eld", token_ids::FOOD), 1),
            ),
        ]),
    )
}
