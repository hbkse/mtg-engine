use crate::helpers::*;
use crate::ids::MARIPOSA_MILITARY_BASE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Mariposa Military Base: You may have this land enter tapped. If you do, you get two rad counters.
// {T}: Add {C}.
// {5}, {T}: Draw a card. This ability costs {1} less to activate for each rad counter you have.
pub fn card() -> CardDefinition {
    CardDefinition::land(MARIPOSA_MILITARY_BASE, "Mariposa Military Base")
        .with_ability(Ability::Static(StaticAbility::MayEnterTapped {
            then: Box::new(Effect::rad_counters(PlayerRef::Controller, 2)),
        }))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                costs_less: Some(Amount::rad_counters(PlayerRef::Controller)),
                ..ActivatedAbility::new(vec![mana("{5}"), Cost::Tap], vec![], Effect::draw(1))
            })
            .with_text("{5}, {T}: Draw a card. This ability costs {1} less to activate for each rad counter you have."),
        )
}
