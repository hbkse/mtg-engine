use crate::helpers::*;
use crate::ids::CYCLONE_SIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Cyclone Sire: Flying
// When this creature dies, you may put three +1/+1 counters on target land you control. If you do, that land becomes a 0/0 Elemental creature with haste that's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CYCLONE_SIRE, "Cyclone Sire", "{4}{U}", &["Elemental"], 3, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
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
            .with_text("When this creature dies, you may put three +1/+1 counters on target land you control. If you do, that land becomes a 0/0 Elemental creature with haste that's still a land."),
        )
}
