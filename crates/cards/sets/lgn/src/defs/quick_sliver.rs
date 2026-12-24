use crate::ids::QUICK_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Quick Sliver: Flash
// Any player may cast Sliver spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUICK_SLIVER, "Quick Sliver", "{1}{G}", &["Sliver"], 1, 1)
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell().subtype("Sliver").for_any_player(),
        }))
}
