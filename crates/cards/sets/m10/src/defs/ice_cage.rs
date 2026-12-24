use crate::ids::ICE_CAGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ice Cage: Enchant creature
// Enchanted creature can't attack or block, and its activated abilities can't be activated.
// When enchanted creature becomes the target of a spell or ability, destroy this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(ICE_CAGE, "Ice Cage", "{1}{U}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantAttackOrBlock,
        }))
        // Mana abilities included (rule 602.5).
        .with_ability(Ability::Static(StaticAbility::cant_be_activated(ObjectFilter::attached())))
        .with_ability(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached(), Who::Any),
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::attached_self())),
            )
            .with_text(
                "When enchanted creature becomes the target of a spell or ability, destroy this Aura.",
            ),
        )
}
