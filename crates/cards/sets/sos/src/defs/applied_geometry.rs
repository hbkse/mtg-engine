use crate::ids::APPLIED_GEOMETRY;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Applied Geometry: Create a token that's a copy of target non-Aura permanent you control, except it's a 0/0 Fractal creature in addition to its other types. Put six +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(APPLIED_GEOMETRY, "Applied Geometry", "{2}{G}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().not_subtype("Aura").you_control(),
        )],
        Effect::seq(vec![
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    power_toughness: Some((0, 0)),
                    add_types: vec![Creature],
                    add_subtypes: vec!["Fractal".to_string()],
                    ..Default::default()
                },
            }
            .named("created"),
            Effect::PutCounters {
                on: Objects::named("created"),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(6),
            },
        ]),
    )
}
