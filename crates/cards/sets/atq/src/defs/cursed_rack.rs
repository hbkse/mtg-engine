use crate::ids::CURSED_RACK;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ControllerFilter;

// Cursed Rack: As this artifact enters, choose an opponent.
// The chosen player's maximum hand size is four.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CURSED_RACK, "Cursed Rack", "{4}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::ChosenPlayer,
            ability: Box::new(StaticAbility::MaximumHandSize(
                mtg_engine_core::effect::Amount::Fixed(4),
            )),
        }))
}
