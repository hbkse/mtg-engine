use crate::helpers::*;
use crate::ids::DRIPPING_TONGUE_ZUBERA;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Dripping-Tongue Zubera: When this creature dies, create a 1/1 colorless Spirit creature token for each Zubera that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRIPPING_TONGUE_ZUBERA, "Dripping-Tongue Zubera", "{1}{G}", &["Zubera", "Spirit"], 1, 2)
.with_ability(Ability::when_dies(Effect::create_tokens_for(PlayerRef::Controller, token("chk", token_ids::SPIRIT_1_1_COLORLESS), zubera_died())).with_text("When this creature dies, create a 1/1 colorless Spirit creature token for each Zubera that died this turn."))
}
