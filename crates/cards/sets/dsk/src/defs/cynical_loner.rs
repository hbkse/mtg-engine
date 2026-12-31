use crate::helpers::*;
use crate::ids::CYNICAL_LONER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Cynical Loner: This creature can't be blocked by Glimmers.
// Survival — At the beginning of your second main phase, if this creature is tapped, you may search your library for a card, put it into your graveyard, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYNICAL_LONER,
        "Cynical Loner",
        "{1}{B}",
        &["Human", "Survivor"],
        3,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Glimmer")),
    }))
    .with_ability(survival(
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library(),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Graveyard,
            }),
        },
        "Survival — At the beginning of your second main phase, if this creature is tapped, you may search your library for a card, put it into your graveyard, then shuffle.",
    ))
}
