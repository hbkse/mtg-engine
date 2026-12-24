use crate::ids::HUNTER_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Hunter Sliver: All Sliver creatures have provoke. (Whenever a Sliver attacks, its controller may have target creature defending player controls untap and block it if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNTER_SLIVER, "Hunter Sliver", "{1}{R}", &["Sliver"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().subtype("Sliver"),
            ability: Box::new(Ability::provoke()),
        }))
}
