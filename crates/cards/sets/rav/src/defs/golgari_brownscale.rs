use crate::ids::GOLGARI_BROWNSCALE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::FilterZone;

// Golgari Brownscale: When this card is put into your hand from your graveyard, you gain 2 life.
// Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card from your graveyard to your hand.)
// Rule 603.10a: the trigger works from the graveyard it leaves.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLGARI_BROWNSCALE,
        "Golgari Brownscale",
        "{1}{G}{G}",
        &["Lizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::this_card_moves(FilterZone::Graveyard, FilterZone::Hand),
            None,
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
        )
        .with_text("When this card is put into your hand from your graveyard, you gain 2 life."),
    )
    .with_ability(Ability::dredge(2))
}
