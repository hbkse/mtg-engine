use crate::ids::LAKE_TOWN_LOOKOUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lake-town Lookout: When this creature dies, recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAKE_TOWN_LOOKOUT,
        "Lake-town Lookout",
        "{W}",
        &["Human", "Scout"],
        1,
        1,
    )
    .with_ability(Ability::when_dies(Effect::recruit()).with_text(
        "When this creature dies, recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)",
    ))
}
