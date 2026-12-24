use crate::helpers::*;
use crate::ids::SALT_ROAD_SKIRMISH;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Salt Road Skirmish: Destroy target creature. Create two 1/1 red Warrior creature tokens. They gain haste until end of turn. Sacrifice them at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SALT_ROAD_SKIRMISH, "Salt Road Skirmish", "{3}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens(token("tdm", token_ids::WARRIOR_1_1_RED), 2).named("created"),
            Effect::gain_keyword(Objects::named("created"), Haste),
            // Rule 603.7c: "them" are the tokens just created.
            at_next_end_step(Effect::sacrifice(Objects::named("created"))),
        ]),
    )
}
