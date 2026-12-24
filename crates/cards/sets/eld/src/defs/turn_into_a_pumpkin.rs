use crate::helpers::*;
use crate::ids::TURN_INTO_A_PUMPKIN;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Turn into a Pumpkin: Return target nonland permanent to its owner's hand. Draw a card.
// Adamant — If at least three blue mana was spent to cast this spell, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(TURN_INTO_A_PUMPKIN, "Turn into a Pumpkin", "{3}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::draw(1),
            Effect::when(
                adamant(ManaType::Blue),
                Effect::create_tokens(token("eld", token_ids::FOOD), 1),
            ),
        ]),
    )
}
