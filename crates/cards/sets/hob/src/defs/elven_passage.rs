use crate::helpers::*;
use crate::ids::ELVEN_PASSAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Elven Passage: {T}, Pay 1 life, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. You may behold an Elf. If you do, untap that land. (To behold an Elf, choose an Elf you control or reveal an Elf card from your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::land(ELVEN_PASSAGE, "Elven Passage").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayLife(1), Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                search_basic_lands(1, CardDestination::BattlefieldTapped).named("fetched"),
                // Rule 701.4a.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Behold {
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Elf"),
                    },
                    then: Some(Box::new(Effect::Untap(Objects::named("fetched")))),
                    otherwise: None,
                },
            ]),
        )
        .with_text("{T}, Pay 1 life, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. You may behold an Elf. If you do, untap that land. (To behold an Elf, choose an Elf you control or reveal an Elf card from your hand.)"),
    )
}
