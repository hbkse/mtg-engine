use crate::ids::SYPHON_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Syphon Sliver: Sliver creatures you control have lifelink. (Damage dealt by a Sliver creature you control also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SYPHON_SLIVER, "Syphon Sliver", "{2}{B}", &["Sliver"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().subtype("Sliver").you_control(),
            ability: Box::new(Ability::Keyword(Lifelink)),
        }))
}
