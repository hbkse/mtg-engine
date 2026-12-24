use crate::helpers::*;
use crate::ids::RENEGADES_GETAWAY;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Renegade's Getaway: Target permanent gains indestructible until end of turn. Create a 1/1 colorless Servo artifact creature token. (Effects that say "destroy" don't destroy a permanent with indestructible, and if it's a creature, it can't be destroyed by damage.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RENEGADES_GETAWAY, "Renegade's Getaway", "{2}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Indestructible),
            Effect::create_tokens(token("aer", token_ids::SERVO), 1),
        ]),
    )
}
