use crate::ids::GOMAZOA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gomazoa: Defender, flying
// {T}: Put this creature and each creature it's blocking on top of their owners' libraries, then those players shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOMAZOA, "Gomazoa", "{2}{U}", &["Jellyfish"], 0, 3)
        .with_keywords(&[Keyword::Defender, Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::creature().any_of(vec![
                        ObjectFilter::attached_self(),
                        ObjectFilter::creature().attacking().in_combat_with_source(),
                    ])),
                    position: LibraryPosition::Shuffled,
                },
            )
            .with_text("{T}: Put this creature and each creature it's blocking on top of their owners' libraries, then those players shuffle."),
        )
}
