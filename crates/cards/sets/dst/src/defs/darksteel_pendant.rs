use crate::helpers::*;
use crate::ids::DARKSTEEL_PENDANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Darksteel Pendant: Indestructible (Effects that say "destroy" don't destroy this artifact.)
// {1}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DARKSTEEL_PENDANT, "Darksteel Pendant", "{2}")
.with_keywords(&[Keyword::Indestructible])
.with_ability(
        Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], Effect::scry(1))
            .with_text("{1}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
    )
}
