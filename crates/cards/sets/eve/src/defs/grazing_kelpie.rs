use crate::helpers::*;
use crate::ids::GRAZING_KELPIE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grazing Kelpie: {G/U}, Sacrifice this creature: Put target card from a graveyard on the bottom of its owner's library.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAZING_KELPIE, "Grazing Kelpie", "{3}{G/U}", &["Beast"], 2, 3)
        .with_ability(
            Ability::activated(
                vec![mana("{G/U}"), Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
            )
            .with_text("{G/U}, Sacrifice this creature: Put target card from a graveyard on the bottom of its owner's library."),
        )
        .with_ability(Ability::persist())
}
