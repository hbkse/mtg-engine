use crate::ids::FAITHFUL_MENDING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Faithful Mending: You gain 2 life, draw two cards, then discard two cards.
// Flashback {1}{W}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FAITHFUL_MENDING, "Faithful Mending", "{W}{U}")
        .with_ability(Ability::flashback("{1}{W}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_life(2),
                Effect::draw(2),
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(Amount::Fixed(2)),
                },
            ]),
        )
}
