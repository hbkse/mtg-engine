use crate::ids::CURTAIN_OF_LIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Curtain of Light: Cast this spell only during combat after blockers are declared. Target unblocked attacking creature becomes blocked. (This spell works on creatures that can't be blocked.) Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CURTAIN_OF_LIGHT, "Curtain of Light", "{1}{W}")
        // Rules 506.8b / 506.8f.
        .with_ability(Ability::CastOnly(Condition::DuringCombatAfterBlockers))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().unblocked(),
            )],
            Effect::seq(vec![
                Effect::BecomeBlocked(Objects::Target(0)),
                Effect::draw(1),
            ]),
        )
}
