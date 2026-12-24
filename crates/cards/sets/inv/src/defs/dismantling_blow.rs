use crate::ids::DISMANTLING_BLOW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dismantling Blow: Kicker {2}{U}
// Destroy target artifact or enchantment. If this spell was kicked, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISMANTLING_BLOW, "Dismantling Blow", "{2}{W}")
        .with_ability(Ability::kicker("{2}{U}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::when(Condition::Kicked, Effect::draw(2)),
            ]),
        )
}
