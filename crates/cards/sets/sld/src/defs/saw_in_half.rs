use crate::ids::SAW_IN_HALF;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saw in Half: Destroy target creature. If that creature dies this way, its controller creates two tokens that are copies of that creature, except their power is half that creature's power and their toughness is half that creature's toughness. Round up each time.
pub fn card() -> CardDefinition {
    // Rule 608.2h: its power and toughness as it last existed on the
    // battlefield.
    let half = |what| Amount::Half {
        of: Box::new(Amount::Quantity {
            of: Objects::Target(0),
            what,
        }),
        round_up: true,
    };
    CardDefinition::instant(SAW_IN_HALF, "Saw in Half", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                Condition::Happened {
                    event: EventFilter::dies(ObjectFilter::creature()),
                    window: Window::ThisResolution,
                },
                Effect::CreateTokenCopies {
                    of: Objects::Target(0),
                    count: Amount::Fixed(2),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: Some(PlayerRef::ControllerOfTarget(0)),
                    except: CopyExceptions {
                        power_toughness_amounts: Some(Box::new((
                            half(Quantity::Power),
                            half(Quantity::Toughness),
                        ))),
                        ..CopyExceptions::default()
                    },
                    tapped: false,
                    attached_to: None,
                },
            ),
        ]),
    )
}
