use crate::helpers::*;
use crate::ids::AGENT_OF_KOTIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Agent of Kotis: Renew — {3}{U}, Exile this card from your graveyard: Put two +1/+1 counters on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AGENT_OF_KOTIS, "Agent of Kotis", "{1}{U}", &["Human", "Rogue"], 2, 1)
        .with_ability(renew(
            "{3}{U}",
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
            "Renew — {3}{U}, Exile this card from your graveyard: Put two +1/+1 counters on target creature. Activate only as a sorcery.",
        ))
}
