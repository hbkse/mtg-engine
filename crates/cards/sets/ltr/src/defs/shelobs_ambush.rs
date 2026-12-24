use crate::helpers::*;
use crate::ids::SHELOBS_AMBUSH;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shelob's Ambush: Target creature gets +1/+2 and gains deathtouch until end of turn. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHELOBS_AMBUSH, "Shelob's Ambush", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 2),
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
        ]),
    )
}
