use crate::helpers::*;
use crate::ids::ROOTRUNNER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Land;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Rootrunner: {G}{G}, Sacrifice this creature: Put target land on top of its owner's library.
// Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROOTRUNNER, "Rootrunner", "{2}{G}{G}", &["Spirit"], 3, 3)
        .with_ability(Ability::soulshift(3))
        .with_ability(
            Ability::activated(
                vec![mana("{G}{G}"), Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(Land),
                )],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                },
            )
            .with_text(
                "{G}{G}, Sacrifice this creature: Put target land on top of its owner's library.",
            ),
        )
}
