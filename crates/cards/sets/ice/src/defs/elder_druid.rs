use crate::helpers::*;
use crate::ids::ELDER_DRUID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elder Druid: {3}{G}, {T}: You may tap or untap target artifact, creature, or land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDER_DRUID,
        "Elder Druid",
        "{3}{G}",
        &["Elf", "Cleric", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[Artifact, Creature, Land]),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("{3}{G}, {T}: You may tap or untap target artifact, creature, or land."),
    )
}
