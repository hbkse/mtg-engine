use crate::helpers::*;
use crate::ids::FATED_CLASH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fated Clash: You may cast this spell as though it had flash if a creature is attacking and a creature is blocking.
// Target creature you control and target creature an opponent controls each gain indestructible until end of turn. Then destroy all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FATED_CLASH, "Fated Clash", "{3}{W}{W}")
        // Rule 601.3d.
        .with_ability(Ability::FlashIf(Condition::All(vec![
            one_exists(ObjectFilter::creature().attacking()),
            one_exists(ObjectFilter::creature().is_blocking()),
        ])))
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::EachTarget, Keyword::Indestructible),
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ]),
        )
}
