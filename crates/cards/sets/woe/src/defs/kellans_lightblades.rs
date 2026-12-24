use crate::ids::KELLANS_LIGHTBLADES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kellan's Lightblades: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// Kellan's Lightblades deals 3 damage to target attacking or blocking creature. If this spell was bargained, destroy that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KELLANS_LIGHTBLADES, "Kellan's Lightblades", "{1}{W}")
        .with_ability(Ability::bargain())
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::if_else(
                Condition::bargained(),
                Effect::Destroy(Objects::Target(0)),
                Effect::damage(3, 0),
            ),
        )
}
