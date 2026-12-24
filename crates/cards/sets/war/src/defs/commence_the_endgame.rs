use crate::helpers::*;
use crate::ids::COMMENCE_THE_ENDGAME;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Commence the Endgame: This spell can't be countered.
// Draw two cards, then amass Zombies X, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMMENCE_THE_ENDGAME, "Commence the Endgame", "{4}{U}{U}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::amass(
                    PlayerRef::Controller,
                    "Zombie",
                    count(ObjectFilter::card_in_hand().you_own()),
                ),
            ]),
        )
}
