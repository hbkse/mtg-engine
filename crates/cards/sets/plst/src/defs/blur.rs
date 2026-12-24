use crate::ids::BLUR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Blur: Exile target creature you control, then return that card to the battlefield under its owner's control.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLUR, "Blur", "{2}{U}").spell(
        vec![TargetSpec::creature().you_control()],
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
