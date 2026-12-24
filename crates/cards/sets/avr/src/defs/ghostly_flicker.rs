use crate::ids::GHOSTLY_FLICKER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ghostly Flicker: Exile two target artifacts, creatures, and/or lands you control, then return those cards to the battlefield under your control.
pub fn card() -> CardDefinition {
    {
        let spec = || {
            TargetSpec::object(
                mtg_engine_core::target::ObjectFilter::permanent()
                    .any_type(&[
                        mtg_engine_core::card::CardType::Artifact,
                        mtg_engine_core::card::CardType::Creature,
                        mtg_engine_core::card::CardType::Land,
                    ])
                    .you_control(),
            )
        };
        CardDefinition::instant(GHOSTLY_FLICKER, "Ghostly Flicker", "{2}{U}").spell(
            vec![spec(), spec()],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
    }
}
