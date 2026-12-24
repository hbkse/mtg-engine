use crate::ids::ACROBATIC_MANEUVER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Acrobatic Maneuver: Exile target creature you control, then return that card to the battlefield under its owner's control.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ACROBATIC_MANEUVER, "Acrobatic Maneuver", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().you_control())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            // Rule 400.7: the returned card is a new object.
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::draw(1),
        ]),
    )
}
