use crate::helpers::*;
use crate::ids::ICETILL_EXPLORER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Icetill Explorer: You may play an additional land on each of your turns.
// You may play lands from your graveyard.
// Landfall — Whenever a land you control enters, mill a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICETILL_EXPLORER,
        "Icetill Explorer",
        "{2}{G}{G}",
        &["Insect", "Scout"],
        2,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_control()
            .with_type(Land),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, mill a card."),
    )
}
