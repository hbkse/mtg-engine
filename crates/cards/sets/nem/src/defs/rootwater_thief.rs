use crate::helpers::*;
use crate::ids::ROOTWATER_THIEF;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, ResolutionCost, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Rootwater Thief: {U}: This creature gains flying until end of turn.
// Whenever this creature deals combat damage to a player, you may pay {2}. If you do, search that player's library for a card and exile it, then the player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOTWATER_THIEF,
        "Rootwater Thief",
        "{1}{U}",
        &["Merfolk", "Rogue"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Flying),
        )
        .with_text("{U}: This creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                // Rule 701.23d: with no stated quality, a card must be
                // found.
                then: Some(Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::LibraryOf(PlayerRef::Triggering),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may pay {2}. If you do, search that player's library for a card and exile it, then the player shuffles."),
    )
}
