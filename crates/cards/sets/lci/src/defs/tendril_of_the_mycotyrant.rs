use crate::helpers::*;
use crate::ids::TENDRIL_OF_THE_MYCOTYRANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tendril of the Mycotyrant: {5}{G}{G}: Put seven +1/+1 counters on target noncreature land you control. It becomes a 0/0 Fungus creature with haste. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENDRIL_OF_THE_MYCOTYRANT,
        "Tendril of the Mycotyrant",
        "{1}{G}",
        &["Fungus", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{G}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_type(CardType::Creature)
                    .you_control(),
            )],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 7),
                // Rule 611.2a: no duration, so it lasts.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Fungus".into()],
                        set_base_pt: Some((0, 0)),
                        add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("{5}{G}{G}: Put seven +1/+1 counters on target noncreature land you control. It becomes a 0/0 Fungus creature with haste. It's still a land."),
    )
}
