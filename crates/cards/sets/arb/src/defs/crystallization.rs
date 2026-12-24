use crate::ids::CRYSTALLIZATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crystallization: Enchant creature
// Enchanted creature can't attack or block.
// When enchanted creature becomes the target of a spell or ability, exile that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CRYSTALLIZATION, "Crystallization", "{G/U}{W}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantAttackOrBlock,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached(), Who::Any),
                vec![],
                Effect::exile(Objects::TriggeringOther),
            )
            .with_text("When enchanted creature becomes the target of a spell or ability, exile that creature."),
        )
}
