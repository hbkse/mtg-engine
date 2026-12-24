use crate::helpers::*;
use crate::ids::HEARTWOOD_SHARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Heartwood Shard: {3}, {T} or {G}, {T}: Target creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HEARTWOOD_SHARD, "Heartwood Shard", "{3}").with_ability(
        Ability::activated(
            shard_cost("{G}"),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        )
        .with_text("{3}, {T} or {G}, {T}: Target creature gains trample until end of turn."),
    )
}
