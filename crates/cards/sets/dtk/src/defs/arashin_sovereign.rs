use crate::ids::ARASHIN_SOVEREIGN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Arashin Sovereign: Flying
// When this creature dies, you may put it on your choice of the top or bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARASHIN_SOVEREIGN, "Arashin Sovereign", "{5}{G}{W}", &["Dragon"], 6, 6)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::Optional { effect: Box::new(Effect::PutIntoLibrary { what: Objects::This, position: LibraryPosition::OwnerChooses }) },
        )
        .with_text("When this creature dies, you may put it on your choice of the top or bottom of its owner's library."),
    )
}
