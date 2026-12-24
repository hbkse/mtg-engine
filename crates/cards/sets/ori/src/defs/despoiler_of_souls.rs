use crate::helpers::*;
use crate::ids::DESPOILER_OF_SOULS;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Despoiler of Souls: This creature can't block.
// {B}{B}, Exile two other creature cards from your graveyard: Return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    // Rules 118.3 / 602.2b: two exile costs, each paid with a different card.
    let other_creature_card = || Cost::ExileMatching(creature_card_in_your_graveyard().other());
    CardDefinition::creature(
        DESPOILER_OF_SOULS,
        "Despoiler of Souls",
        "{B}{B}",
        &["Horror"],
        3,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(graveyard_ability(
        vec![mana("{B}{B}"), other_creature_card(), other_creature_card()],
        Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: true,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
        None,
        "{B}{B}, Exile two other creature cards from your graveyard: Return this card from your graveyard to the battlefield.",
    ))
}
