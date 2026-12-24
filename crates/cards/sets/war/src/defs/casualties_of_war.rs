use crate::ids::CASUALTIES_OF_WAR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Casualties of War: Choose one or more —
// • Destroy target artifact.
// • Destroy target creature.
// • Destroy target enchantment.
// • Destroy target land.
// • Destroy target planeswalker.
pub fn card() -> CardDefinition {
    let destroy = |t: CardType| {
        (
            vec![TargetSpec::object(ObjectFilter::permanent().with_type(t))],
            Effect::Destroy(Objects::Target(0)),
        )
    };
    CardDefinition::sorcery(CASUALTIES_OF_WAR, "Casualties of War", "{2}{B}{B}{G}{G}")
        .modal_choose(
            5,
            false,
            vec![
                destroy(CardType::Artifact),
                destroy(CardType::Creature),
                destroy(CardType::Enchantment),
                destroy(CardType::Land),
                destroy(CardType::Planeswalker),
            ],
        )
        .choosing_at_least(1)
}
