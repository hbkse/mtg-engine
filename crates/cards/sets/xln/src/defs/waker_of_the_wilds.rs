use crate::helpers::*;
use crate::ids::WAKER_OF_THE_WILDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Waker of the Wilds: {X}{G}{G}: Put X +1/+1 counters on target land you control. That land becomes a 0/0 Elemental creature with haste. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAKER_OF_THE_WILDS,
        "Waker of the Wilds",
        "{2}{G}{G}",
        &["Merfolk", "Shaman"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}{G}{G}")],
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
                // Rule 611.2a: no duration, so it lasts indefinitely.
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
            ]),
        )
        .with_text("{X}{G}{G}: Put X +1/+1 counters on target land you control. That land becomes a 0/0 Elemental creature with haste. It's still a land."),
    )
}
