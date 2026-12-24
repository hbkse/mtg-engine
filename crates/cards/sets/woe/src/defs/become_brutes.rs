use crate::helpers::*;
use crate::ids::BECOME_BRUTES;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Become Brutes: One or two target creatures each gain haste until end of turn. For each of those creatures, create a Monster Role token attached to it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BECOME_BRUTES, "Become Brutes", "{1}{R}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature().optional()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::EachTarget, Haste),
            // Rule 303.4f: one Role for each of those creatures.
            create_role(token_ids::MONSTER, Objects::EachTarget),
        ]),
    )
}
