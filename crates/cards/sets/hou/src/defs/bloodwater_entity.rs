use crate::helpers::*;
use crate::ids::BLOODWATER_ENTITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bloodwater Entity: Flying
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// When this creature enters, you may put target instant or sorcery card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOODWATER_ENTITY, "Bloodwater Entity", "{1}{U}{R}", &["Elemental"], 2, 2).with_keywords(&[Keyword::Flying]).with_ability(Ability::prowess()).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::Optional { effect: Box::new(Effect::PutIntoLibrary { what: Objects::Target(0), position: LibraryPosition::Top }) },
        )
        .with_text("When this creature enters, you may put target instant or sorcery card from your graveyard on top of your library."),
    )
}
