use crate::helpers::*;
use crate::ids::LILIANAS_TALENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Liliana's Talent: Enchant planeswalker
// Enchanted planeswalker has "[−8]: Put all creature cards from all graveyards onto the battlefield under your control."
// Whenever a creature deals damage to enchanted planeswalker, destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LILIANAS_TALENT,
        "Liliana's Talent",
        "{B}{B}",
        planeswalker(),
    )
    .with_ability(have(
        ObjectFilter::attached(),
        Ability::loyalty(
            -8,
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )),
        )
        .with_text("−8: Put all creature cards from all graveyards onto the battlefield under your control."),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::creature())
                    .object(ObjectFilter::attached()),
            ),
            vec![],
            Effect::Destroy(Objects::TriggeringOther),
        )
        .with_text("Whenever a creature deals damage to enchanted planeswalker, destroy that creature."),
    )
}
