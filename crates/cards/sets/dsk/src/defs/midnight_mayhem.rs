use crate::helpers::*;
use crate::ids::MIDNIGHT_MAYHEM;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Midnight Mayhem: Create three 1/1 red Gremlin creature tokens. Gremlins you control gain menace, lifelink, and haste until end of turn. (A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    // Rule 611.2c: the Gremlins (permanents) you control as this resolves.
    let gremlins = || Objects::Matching(ObjectFilter::permanent().subtype("Gremlin").you_control());
    CardDefinition::sorcery(MIDNIGHT_MAYHEM, "Midnight Mayhem", "{2}{R}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("dsk", token_ids::GREMLIN_1_1_RED), 3),
            Effect::gain_keyword(gremlins(), Menace),
            Effect::gain_keyword(gremlins(), Lifelink),
            Effect::gain_keyword(gremlins(), Haste),
        ]),
    )
}
