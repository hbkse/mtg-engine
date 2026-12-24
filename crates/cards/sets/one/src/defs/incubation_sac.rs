use crate::helpers::*;
use crate::ids::INCUBATION_SAC;
use crate::token_ids;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Incubation Sac: This artifact enters with three oil counters on it.
// {4}, {T}, Remove an oil counter from this artifact: Create a 3/3 colorless Phyrexian Golem artifact creature token. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INCUBATION_SAC, "Incubation Sac", "{G}")
        .with_ability(enters_with_oil(3))
        .with_ability(
            activated(
                vec![
                    mana("{4}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: oil(),
                        count: 1,
                    },
                ],
                vec![],
                Effect::create_tokens(token("one", token_ids::PHYREXIAN_GOLEM), 1),
                true,
                false,
                None,
            )
            .with_text("{4}, {T}, Remove an oil counter from this artifact: Create a 3/3 colorless Phyrexian Golem artifact creature token. Activate only as a sorcery."),
        )
}
