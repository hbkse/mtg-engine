use crate::helpers::*;
use crate::ids::KARAMETRAS_BLESSING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Karametra's Blessing: Target creature gets +2/+2 until end of turn. If it's an enchanted creature or enchantment creature, it also gains hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KARAMETRAS_BLESSING, "Karametra's Blessing", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: enchanted_or_enchantment_creature(),
                },
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                ]),
            ),
        ]),
    )
}
