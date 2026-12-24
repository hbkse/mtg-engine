use crate::ids::HEROIC_TEAMWORK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Heroic Teamwork: Teamwork 3 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 3 or more.)
// One or two target creatures each get +2/+1 until end of turn. If this spell was cast using teamwork, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEROIC_TEAMWORK, "Heroic Teamwork", "{2}{W}")
        .with_ability(Ability::teamwork(3))
        .spell(
            vec![TargetSpec::creature(), TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::pump(Objects::EachTarget, 2, 1),
                Effect::when(Condition::CastUsingTeamwork, Effect::draw(1)),
            ]),
        )
}
