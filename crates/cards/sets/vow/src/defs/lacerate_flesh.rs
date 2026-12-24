use crate::helpers::*;
use crate::ids::LACERATE_FLESH;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lacerate Flesh: Lacerate Flesh deals 4 damage to target creature. Create a number of Blood tokens equal to the amount of excess damage dealt to that creature this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LACERATE_FLESH, "Lacerate Flesh", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(4, 0).named("damaged"),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("vow", token_ids::BLOOD),
                Amount::excess_named("damaged"),
            ),
        ]),
    )
}
