use crate::helpers::*;
use crate::ids::TEFERIS_TALENT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Teferi's Talent: Enchant planeswalker
// Enchanted planeswalker has "[−12]: You get an emblem with 'You may activate loyalty abilities of planeswalkers you control on any player's turn any time you could cast an instant.'"
// Whenever you draw a card, put a loyalty counter on enchanted planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TEFERIS_TALENT,
        "Teferi's Talent",
        "{3}{U}{U}",
        planeswalker(),
    )
    .with_ability(have(
        ObjectFilter::attached(),
        Ability::loyalty(
            -12,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::Static(
                    StaticAbility::LoyaltyAbilitiesAtInstantSpeed {
                        filter: planeswalkers_you_control(),
                    },
                )],
            },
        )
        .with_text("−12: You get an emblem with 'You may activate loyalty abilities of planeswalkers you control on any player's turn any time you could cast an instant.'"),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            put_counters(Objects::Attached, CounterKind::Loyalty, 1),
        )
        .with_text("Whenever you draw a card, put a loyalty counter on enchanted planeswalker."),
    )
}
