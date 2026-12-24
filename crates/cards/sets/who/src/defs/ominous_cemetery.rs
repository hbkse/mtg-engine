use crate::helpers::mana;
use crate::ids::OMINOUS_CEMETERY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Ominous Cemetery: {T}: Add {C}.
// {5}, {T}, Exile this land: Target creature's owner shuffles it into their library.
pub fn card() -> CardDefinition {
    CardDefinition::land(OMINOUS_CEMETERY, "Ominous Cemetery")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap, Cost::ExileThis],
                vec![TargetSpec::creature()],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Shuffled,
                },
            )
            .with_text("{5}, {T}, Exile this land: Target creature's owner shuffles it into their library."),
        )
}
