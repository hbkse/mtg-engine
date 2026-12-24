use crate::helpers::*;
use crate::ids::FANG_ROKUS_COMPANION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, Quantity,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Fang, Roku's Companion: Flying
// Whenever Fang attacks, another target legendary creature you control gets +X/+0 until end of turn, where X is Fang's power.
// When Fang dies, if he wasn't a Spirit, return this card to the battlefield under your control. He's a Spirit in addition to his other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANG_ROKUS_COMPANION,
        "Fang, Roku's Companion",
        "{3}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                creatures_you_control()
                    .supertype(Supertype::Legendary)
                    .other(),
            )],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever Fang attacks, another target legendary creature you control gets +X/+0 until end of turn, where X is Fang's power."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::dies(ObjectFilter::attached_self()),
            // Whether he was a Spirit as he last existed on the battlefield (603.10a).
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Spirit"),
            })),
            vec![],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Triggering),
                Effect::Continuous {
                    what: Objects::Triggering,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: strings(&["Spirit"]),
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("When Fang dies, if he wasn't a Spirit, return this card to the battlefield under your control. He's a Spirit in addition to his other types."),
    )
}
