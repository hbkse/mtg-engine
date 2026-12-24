use crate::helpers::*;
use crate::ids::CLEAVER_SKAAB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cleaver Skaab: {3}, {T}, Sacrifice another Zombie: Create two tokens that are copies of the sacrificed creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLEAVER_SKAAB,
        "Cleaver Skaab",
        "{3}{U}",
        &["Zombie", "Horror"],
        2,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}"),
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .subtype("Zombie")
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            // Rules 608.2h / 707.2: the copiable values it last had.
            Effect::CreateTokenCopies {
                of: Objects::PermanentsPaidForCost,
                count: Amount::Fixed(2),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                tapped: false,
                attached_to: None,
            },
        )
        .with_text("{3}, {T}, Sacrifice another Zombie: Create two tokens that are copies of the sacrificed creature."),
    )
}
