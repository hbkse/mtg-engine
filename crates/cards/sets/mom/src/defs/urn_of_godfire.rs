use crate::helpers::*;
use crate::ids::URN_OF_GODFIRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::TargetSpec;

// Urn of Godfire: {2}: Add one mana of any color.
// {6}, {T}, Sacrifice this artifact: Destroy target creature or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(URN_OF_GODFIRE, "Urn of Godfire", "{1}")
        .with_ability(mana_ability(
            vec![mana("{2}")],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{6}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    artifact_or_enchantment_or_creature_filter(),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text(
                "{6}, {T}, Sacrifice this artifact: Destroy target creature or enchantment.",
            ),
        )
}

fn artifact_or_enchantment_or_creature_filter() -> mtg_engine_core::target::ObjectFilter {
    mtg_engine_core::target::ObjectFilter::permanent().any_type(&[
        mtg_engine_core::card::CardType::Creature,
        mtg_engine_core::card::CardType::Enchantment,
    ])
}
