use crate::helpers::*;
use crate::ids::AWAKENING_OF_VITU_GHAZI;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Awakening of Vitu-Ghazi: Put nine +1/+1 counters on target land you control. It becomes a legendary 0/0 Elemental creature with haste named Vitu-Ghazi. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        AWAKENING_OF_VITU_GHAZI,
        "Awakening of Vitu-Ghazi",
        "{3}{G}{G}",
    )
    .spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(9),
            },
            // Rule 611.2a: no duration, so it lasts indefinitely.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_supertypes: vec![mtg_engine_core::card::Supertype::Legendary],
                    add_subtypes: strings(&["Elemental"]),
                    set_base_pt: Some((0, 0)),
                    set_name: Some("Vitu-Ghazi".to_string()),
                    add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        ]),
    )
}
