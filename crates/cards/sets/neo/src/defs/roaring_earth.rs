use crate::helpers::*;
use crate::ids::ROARING_EARTH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Roaring Earth: Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature or Vehicle you control.
// Channel — {X}{G}{G}, Discard this card: Put X +1/+1 counters on target land you control. It becomes a 0/0 green Spirit creature with haste. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROARING_EARTH, "Roaring Earth", "{1}{G}")
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![TargetSpec::object(creature_or_vehicle().you_control())],
                plus_counter(0),
            )
            .with_text("Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature or Vehicle you control."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{X}{G}{G}"), Cost::DiscardThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::X,
                    },
                    // Rule 205.1b: a creature in addition to its other types
                    // (it's still a land); no duration.
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Spirit".to_string()],
                            set_colors: Some(vec![Color::Green]),
                            set_base_pt: Some((0, 0)),
                            add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("Channel — {X}{G}{G}, Discard this card: Put X +1/+1 counters on target land you control. It becomes a 0/0 green Spirit creature with haste. It's still a land."),
        )
}
