use crate::helpers::*;
use crate::ids::NOYAN_DAR_ROIL_SHAPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;

// Noyan Dar, Roil Shaper: Whenever you cast an instant or sorcery spell, you may put three +1/+1 counters on target land you control. If you do, that land becomes a 0/0 Elemental creature with haste that's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOYAN_DAR_ROIL_SHAPER,
        "Noyan Dar, Roil Shaper",
        "{3}{W}{U}",
        &["Merfolk", "Ally"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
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
        .with_text("Whenever you cast an instant or sorcery spell, you may put three +1/+1 counters on target land you control. If you do, that land becomes a 0/0 Elemental creature with haste that's still a land."),
    )
}
