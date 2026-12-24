use crate::ids::S_S_BOTANY_BAY;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// S.S. Botany Bay: {T}: Each opponent exiles a card from their graveyard. You may exile a card from your graveyard.
// Station
// 8+ | Flying
// Whenever S.S. Botany Bay deals combat damage to a player, return each creature card you own exiled with it to the battlefield.
pub fn card() -> CardDefinition {
    let exile_from_graveyard = |player: PlayerRef, min: u32| Effect::ChooseCards {
        chooser: player,
        from: CardSource::GraveyardOf(player),
        filter: ObjectFilter::card_in_graveyard(),
        min,
        max: 1,
        // Rule 607.2a: exiled with it, for its linked ability.
        destination: CardDestination::ExileWithSource,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::artifact(S_S_BOTANY_BAY, "S.S. Botany Bay", "{3}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_pt(3, 5)

        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(exile_from_graveyard(PlayerRef::ThatPlayer, 1)),
                    },
                    exile_from_graveyard(PlayerRef::Controller, 0),
                ]),
            )
            .with_text("{T}: Each opponent exiles a card from their graveyard. You may exile a card from your graveyard."),
        )
        .with_ability(Ability::station())
        .station_symbol(
            8,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    Effect::put_onto_battlefield(Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .with_type(CardType::Creature)
                            .you_own()
                            .exiled_with_source(),
                    )),
                )
                .with_text("Whenever S.S. Botany Bay deals combat damage to a player, return each creature card you own exiled with it to the battlefield."),
            ],
            true,
        )
}
