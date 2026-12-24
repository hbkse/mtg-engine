use crate::helpers::*;
use crate::ids::NARFI_BETRAYER_KING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Narfi, Betrayer King: Other snow and Zombie creatures you control get +1/+1.
// {S}{S}{S}: Return this card from your graveyard to the battlefield tapped. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        NARFI_BETRAYER_KING,
        "Narfi, Betrayer King",
        "{3}{U}{B}",
        &["Zombie", "Wizard"],
        4,
        3,
    )
    .legendary()
    .with_supertype(Supertype::Snow)
    .with_ability(Ability::anthem(
        ObjectFilter::creature().you_control().other().any_of(vec![
            any().supertype(Supertype::Snow),
            any().subtype("Zombie"),
        ]),
        1,
        1,
    ))
    .with_ability(graveyard_ability(
        vec![mana("{S}{S}{S}")],
        Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: true,
            counters: vec![],
        },
        None,
        "{S}{S}{S}: Return this card from your graveyard to the battlefield tapped.",
    ))
}
