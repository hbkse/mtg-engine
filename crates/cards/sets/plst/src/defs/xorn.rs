use crate::helpers::token;
use crate::ids::XORN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Xorn: If you would create one or more Treasure tokens, instead create those tokens plus an additional Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(XORN, "Xorn", "{2}{R}", &["Elemental"], 3, 2).with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::Any,
                what: Some(ObjectFilter::permanent().you_own().subtype("Treasure")),
            },
            instead: Instead::AlsoCreateToken(Box::new(token("afr", token_ids::TREASURE))),
        }),
    )
}
