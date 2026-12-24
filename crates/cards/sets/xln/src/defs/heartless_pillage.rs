use crate::helpers::*;
use crate::ids::HEARTLESS_PILLAGE;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Heartless Pillage: Target opponent discards two cards.
// Raid — If you attacked this turn, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HEARTLESS_PILLAGE, "Heartless Pillage", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            discard_for(2, PlayerRef::Target(0)),
            Effect::when(
                Condition::you_attacked_this_turn(),
                Effect::create_tokens(token("xln", token_ids::TREASURE), 1),
            ),
        ]),
    )
}
