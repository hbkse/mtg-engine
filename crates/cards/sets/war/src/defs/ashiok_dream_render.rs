use crate::ids::ASHIOK_DREAM_RENDER;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ashiok, Dream Render: Spells and abilities your opponents control can't cause their controller to search their library.
// −1: Target player mills four cards. Then exile each opponent's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ASHIOK_DREAM_RENDER,
        "Ashiok, Dream Render",
        "{1}{U/B}{U/B}",
        "Ashiok",
        5,
    )
    .legendary()
    // Rules 701.23 / 101.2.
    .with_ability(Ability::Static(StaticAbility::cant_search_own_libraries(
        Who::Opponent,
    )))
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(4),
                },
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().opponent_controls(),
                )),
            ]),
        )
        .with_text("−1: Target player mills four cards. Then exile each opponent's graveyard."),
    )
}
