use crate::helpers::*;
use crate::ids::DREAD_CHARGE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Dread Charge: Black creatures you control can't be blocked this turn except by black creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DREAD_CHARGE, "Dread Charge", "{3}{B}").spell(
        vec![],
        // Rule 611.2c: also those you get later this turn.
        Effect::restrict(
            Objects::Matching(creatures_you_control().color(Color::Black)),
            Restriction::CantBeBlockedBy(ObjectFilter::creature().not_color(Color::Black)),
        ),
    )
}
