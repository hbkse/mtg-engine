use crate::helpers::{graveyard_ability, mana};
use crate::ids::THE_SOUND_OF_DRUMS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Sound of Drums: Enchant creature
// Enchanted creature is goaded.
// If enchanted creature would deal combat damage to a permanent or player, it deals double that damage instead.
// {2}{R}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        THE_SOUND_OF_DRUMS,
        "The Sound of Drums",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    // Rule 701.15b.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::Goaded,
    }))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: ObjectFilter::attached(),
            opponents_only: false,
            to_player: None,
            combat: Some(true),
        },
        instead: Instead::Double,
    }))
    .with_ability(graveyard_ability(
        vec![mana("{2}{R}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{R}: Return this card from your graveyard to your hand.",
    ))
}
