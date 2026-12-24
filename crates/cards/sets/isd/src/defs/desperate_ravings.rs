use crate::ids::DESPERATE_RAVINGS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Desperate Ravings: Draw two cards, then discard a card at random.
// Flashback {2}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DESPERATE_RAVINGS, "Desperate Ravings", "{1}{R}")
        .with_ability(Ability::flashback("{2}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::DiscardAtRandom {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
            ]),
        )
}
