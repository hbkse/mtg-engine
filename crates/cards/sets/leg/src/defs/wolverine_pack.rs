use crate::ids::WOLVERINE_PACK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Wolverine Pack: Rampage 2 (Whenever this creature becomes blocked, it gets +2/+2 until end of turn for each creature blocking it beyond the first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOLVERINE_PACK,
        "Wolverine Pack",
        "{2}{G}{G}",
        &["Wolverine"],
        2,
        4,
    )
    .with_ability(Ability::rampage(2))
}
