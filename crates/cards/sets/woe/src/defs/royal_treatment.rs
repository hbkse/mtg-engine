use crate::helpers::*;
use crate::ids::ROYAL_TREATMENT;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Hexproof;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Royal Treatment: Target creature you control gains hexproof until end of turn. Create a Royal Role token attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROYAL_TREATMENT, "Royal Treatment", "{G}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Hexproof),
            create_role(token_ids::ROYAL, Objects::Target(0)),
        ]),
    )
}
