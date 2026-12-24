use crate::helpers::*;
use crate::ids::MAGDA_BRAZEN_OUTLAW;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Magda, Brazen Outlaw: Other Dwarves you control get +1/+0.
// Whenever a Dwarf you control becomes tapped, create a Treasure token.
// Sacrifice five Treasures: Search your library for an artifact or Dragon card, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let treasure =
        || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Treasure").you_control());
    CardDefinition::creature(
        MAGDA_BRAZEN_OUTLAW,
        "Magda, Brazen Outlaw",
        "{1}{R}",
        &["Dwarf", "Berserker"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().subtype("Dwarf").you_control().other(),
        1,
        0,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::permanent().subtype("Dwarf").you_control()),
            vec![],
            Effect::create_tokens(token("khm", token_ids::TREASURE), 1),
        )
        .with_text("Whenever a Dwarf you control becomes tapped, create a Treasure token."),
    )
    .with_ability(
        Ability::activated(
            vec![treasure(), treasure(), treasure(), treasure(), treasure()],
            vec![],
            Effect::search_library(
                ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                    ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
                ]),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("Sacrifice five Treasures: Search your library for an artifact or Dragon card, put that card onto the battlefield, then shuffle."),
    )
}
