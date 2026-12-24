use crate::ids::CHARGE_THROUGH;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Charge Through: Target creature gains trample until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHARGE_THROUGH, "Charge Through", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Trample),
            Effect::draw(1),
        ]),
    )
}
