use crate::helpers::*;
use crate::ids::MIRROR_UNIVERSE_INTRUSION;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mirror Universe Intrusion: Kicker {4}{U}{B} (You may pay an additional {4}{U}{B} as you cast this spell.)
// Create a token that's a copy of target creature an opponent controls, except it has menace. If this spell was kicked, instead for each creature target opponent controls, create a token that's a copy of that creature, except it has menace.
pub fn card() -> CardDefinition {
    let menace = || CopyExceptions {
        add_abilities: vec![Ability::Keyword(Keyword::Menace)],
        ..Default::default()
    };
    CardDefinition::sorcery(
        MIRROR_UNIVERSE_INTRUSION,
        "Mirror Universe Intrusion",
        "{1}{U}{B}",
    )
    .with_ability(Ability::kicker("{4}{U}{B}"))
    .spell(
        // Rule 601.2c: kicked, it targets the opponent instead of a creature.
        vec![
            TargetSpec::object(ObjectFilter::creature().opponent_controls()).unless_kicked(),
            TargetSpec::opponent().if_kicked(),
        ],
        Effect::if_else(
            Condition::Kicked,
            token_copy(
                Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                menace(),
            ),
            token_copy(Objects::Target(0), menace()),
        ),
    )
}
