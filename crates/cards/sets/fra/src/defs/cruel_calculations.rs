use crate::ids::CRUEL_CALCULATIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Cruel Calculations: Draw X cards, where X is the number of cards that were put into target player's graveyard from their library this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRUEL_CALCULATIONS, "Cruel Calculations", "{2}{U}").spell(
        vec![TargetSpec::player()],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::cards_put_into_graveyard_from_library_this_turn(PlayerRef::Target(0)),
        },
    )
}
