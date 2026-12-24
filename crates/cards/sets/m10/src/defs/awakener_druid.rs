use crate::ids::AWAKENER_DRUID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Awakener Druid: When this creature enters, target Forest becomes a 4/5 green Treefolk creature for as long as this creature remains on the battlefield. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AWAKENER_DRUID,
        "Awakener Druid",
        "{2}{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Forest"),
            )],
            // Rule 611.2b: while the Druid remains on the battlefield. Rule
            // 205.1b: "it's still a land": the creature type is added.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![Creature],
                        add_subtypes: vec!["Treefolk".to_string()],
                        set_colors: Some(vec![Color::Green]),
                        set_base_pt: Some((4, 5)),
                        ..Default::default()
                    }),
                    // `ForAsLongAs` replaces the "until end of turn"
                    // duration with its own.
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("When this creature enters, target Forest becomes a 4/5 green Treefolk creature for as long as this creature remains on the battlefield. It's still a land."),
    )
}
