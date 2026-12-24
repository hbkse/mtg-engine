use crate::helpers::*;
use crate::ids::ARMILLARY_SPHERE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Armillary Sphere: {2}, {T}, Sacrifice this artifact: Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARMILLARY_SPHERE, "Armillary Sphere", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            search_basic_lands(2, CardDestination::Hand),
        )
        .with_text("{2}, {T}, Sacrifice this artifact: Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle."),
    )
}
