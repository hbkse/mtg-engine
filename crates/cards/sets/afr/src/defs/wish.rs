use crate::ids::WISH;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wish: You may play a card you own from outside the game this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WISH, "Wish", "{2}{R}").spell(
        vec![],
        // Rules 113.1b / 400.11b / 601.3: a permission this turn, for one
        // card (it ends as it's used); the card is chosen as it's played,
        // with its costs paid and its timing followed.
        Effect::player_gets(
            PlayerRef::Controller,
            StaticAbility::MayPlay {
                filter: ObjectFilter::card_outside_the_game(),
                cast_only: false,
                free: false,
                once_per_type: false,
                condition: Some(Condition::PermissionUnusedThisTurn),
                additional_costs: vec![],
                life_for_mana_value: false,
                exiled_instead_of_graveyard: false,
            },
        ),
    )
}
