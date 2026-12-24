use crate::ids::DEEPROOT_WAYFINDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Deeproot Wayfinder: Whenever this creature deals combat damage to a player or battle, surveil 1, then you may return a land card from your graveyard to the battlefield tapped. (To surveil 1, look at the top card of your library. You may put that card into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPROOT_WAYFINDER,
        "Deeproot Wayfinder",
        "{1}{G}",
        &["Merfolk", "Scout"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_combat_damage_to_player_or_battle(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                Effect::surveil(1),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Land)
                        .you_own(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player or battle, surveil 1, then you may return a land card from your graveyard to the battlefield tapped."),
    )
}
