use crate::helpers::*;
use crate::ids::ROWANS_GRIM_SEARCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Rowan's Grim Search: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// If this spell was bargained, look at the top four cards of your library, then put up to two of them back on top of your library in any order and the rest into your graveyard.
// You draw two cards and you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROWANS_GRIM_SEARCH, "Rowan's Grim Search", "{2}{B}")
        .with_ability(Ability::bargain())
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::when(
                    Condition::bargained(),
                    // Rule 401.4: the chooser orders the cards put on top.
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(4),
                        filter: ObjectFilter::card_in_library(),
                        min: 0,
                        max: 2,
                        destination: CardDestination::TopOfLibrary,
                        rest: RestDestination::Graveyard,
                        together: vec![],
                    },
                ),
                Effect::draw(2),
                lose(2, PlayerRef::Controller),
            ]),
        )
}
