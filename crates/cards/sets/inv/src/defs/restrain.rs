use crate::ids::RESTRAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Restrain: Prevent all combat damage that would be dealt by target attacking creature this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESTRAIN, "Restrain", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::seq(vec![
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
            Effect::draw(1),
        ]),
    )
}
