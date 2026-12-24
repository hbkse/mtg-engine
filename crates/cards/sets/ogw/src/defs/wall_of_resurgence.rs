use crate::helpers::*;
use crate::ids::WALL_OF_RESURGENCE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;

// Wall of Resurgence: Defender
// When this creature enters, you may put three +1/+1 counters on target land you control. If you do, that land becomes a 0/0 Elemental creature with haste that's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_RESURGENCE, "Wall of Resurgence", "{2}{W}", &["Wall"], 0, 6)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![land_you_control()],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 3),
                        // Rule 611.2a: no duration.
                        Effect::Continuous {
                            what: Objects::Target(0),
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                add_types: vec![CardType::Creature],
                                add_subtypes: vec!["Elemental".into()],
                                set_base_pt: Some((0, 0)),
                                add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                                ..Default::default()
                            }),
                            until_end_of_turn: false,
                        },
                    ])),
                },
            )
            .with_text("When this creature enters, you may put three +1/+1 counters on target land you control. If you do, that land becomes a 0/0 Elemental creature with haste that's still a land."),
        )
}
