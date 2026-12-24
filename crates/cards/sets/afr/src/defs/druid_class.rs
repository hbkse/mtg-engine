use crate::helpers::*;
use crate::ids::DRUID_CLASS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Druid Class: (Gain the next level as a sorcery to add its ability.)
// Landfall — Whenever a land you control enters, you gain 1 life.
// {2}{G}: Level 2
// You may play an additional land on each of your turns.
// {4}{G}: Level 3
// When this Class becomes level 3, target land you control becomes a creature with haste and "This creature's power and toughness are each equal to the number of lands you control." It's still a land.
pub fn card() -> CardDefinition {
    let lands = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::Count,
    };
    CardDefinition::class(DRUID_CLASS, "Druid Class", "{1}{G}")
        .with_ability(
            Ability::triggered(landfall(), vec![], Effect::gain_life(1))
                .with_text("Landfall — Whenever a land you control enters, you gain 1 life."),
        )
        .class_level(2, "{2}{G}", vec![Ability::Static(StaticAbility::AdditionalLand)])
        .class_level(
            3,
            "{4}{G}",
            vec![
                Ability::triggered(
                    Trigger::this_class_becomes_level(3),
                    vec![land_you_control()],
                    // Rule 611.2a: no duration, so it lasts while the land
                    // stays on the battlefield. Rule 604.3a: the gained
                    // ability isn't characteristic-defining; it sets the
                    // land's power and toughness in layer 7b (613.4b).
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_abilities: vec![
                                Ability::Keyword(Keyword::Haste),
                                Ability::Static(StaticAbility::CharacteristicPowerToughness {
                                    power: lands(),
                                    toughness: lands(),
                                }),
                            ],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                )
                .with_text("When this Class becomes level 3, target land you control becomes a creature with haste and \"This creature's power and toughness are each equal to the number of lands you control.\" It's still a land."),
            ],
        )
}
