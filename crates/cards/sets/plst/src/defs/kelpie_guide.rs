use crate::helpers::*;
use crate::ids::KELPIE_GUIDE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kelpie Guide: {T}: Untap another target permanent you control.
// {T}: Tap target permanent. Activate only if you control eight or more lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KELPIE_GUIDE, "Kelpie Guide", "{2}{U}", &["Beast"], 2, 2)
        .with_ability(
            activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().you_control().other(),
                )],
                Effect::Untap(Objects::Target(0)),
                false,
                false,
                None,
            )
            .with_text("{T}: Untap another target permanent you control."),
        )
        .with_ability(
            activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Tap(Objects::Target(0)),
                false,
                false,
                Some(control_at_least(
                    ObjectFilter::permanent().with_type(CardType::Land),
                    8,
                )),
            )
            .with_text(
                "{T}: Tap target permanent. Activate only if you control eight or more lands.",
            ),
        )
}
