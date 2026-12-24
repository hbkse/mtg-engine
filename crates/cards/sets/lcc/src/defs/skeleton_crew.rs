use crate::helpers::*;
use crate::ids::SKELETON_CREW;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Skeleton Crew: Each other creature you control that's a Skeleton or Pirate gets +1/+1.
// Whenever one or more creature cards leave your graveyard, create a 2/2 black Skeleton Pirate creature token. (This ability triggers only from the battlefield.)
// {5}{B}: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKELETON_CREW,
        "Skeleton Crew",
        "{3}{B}",
        &["Skeleton", "Pirate"],
        3,
        3,
    )
    .with_ability(Ability::anthem(
        creatures_you_control()
            .other()
            .subtype("Skeleton")
            .subtype("Pirate"),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            // Rule 603.10a: a card leaving a graveyard looks back in time,
            // so this creature's own return doesn't trigger it.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .you_own()
                            .with_type(CardType::Creature),
                    ),
            ),
            vec![],
            Effect::create_tokens(token("lcc", token_ids::SKELETON_PIRATE), 1),
        )
        .with_text("Whenever one or more creature cards leave your graveyard, create a 2/2 black Skeleton Pirate creature token. (This ability triggers only from the battlefield.)"),
    )
    .with_ability(graveyard_ability(
        vec![mana("{5}{B}")],
        Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: true,
            under: None,
            attached_to: None,
            tapped: true,
            counters: vec![],
        },
        None,
        "{5}{B}: Return this card from your graveyard to the battlefield tapped.",
    ))
}
