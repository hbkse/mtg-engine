use crate::helpers::*;
use crate::ids::ARRESTERS_ADMONITION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Arrester's Admonition: Return target creature to its owner's hand.
// Addendum — If you cast this spell during your main phase, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARRESTERS_ADMONITION, "Arrester's Admonition", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::when(addendum(), Effect::draw(1)),
        ]),
    )
}
