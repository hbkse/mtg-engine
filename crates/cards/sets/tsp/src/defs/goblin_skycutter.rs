use crate::ids::GOBLIN_SKYCUTTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Skycutter: Sacrifice this creature: It deals 2 damage to target creature with flying. That creature loses flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_SKYCUTTER,
        "Goblin Skycutter",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::seq(vec![
                Effect::damage(2, 0),
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Flying],
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("Sacrifice this creature: It deals 2 damage to target creature with flying. That creature loses flying until end of turn."),
    )
}
