use crate::ids::INTO_THE_MAW_OF_HELL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Into the Maw of Hell: Destroy target land. Into the Maw of Hell deals 13 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INTO_THE_MAW_OF_HELL, "Into the Maw of Hell", "{4}{R}{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)),
            TargetSpec::creature().separate_word(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::damage(13, 1),
        ]),
    )
}
