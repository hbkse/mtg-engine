use crate::ids::CRUEL_ALLIANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cruel Alliance: Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 2 or more.)
// Exile target creature with mana value 3 or less. If this spell was cast using teamwork, instead exile target creature and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRUEL_ALLIANCE, "Cruel Alliance", "{2}{B}")
        .with_ability(Ability::teamwork(2))
        .spell(
            // Rule 702.194c: the teamwork text replaces the target.
            vec![
                TargetSpec::object(ObjectFilter::creature().max_mana_value(3)).unless_teamwork(),
                TargetSpec::creature().if_teamwork(),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::when(Condition::CastUsingTeamwork, Effect::gain_life(3)),
            ]),
        )
}
