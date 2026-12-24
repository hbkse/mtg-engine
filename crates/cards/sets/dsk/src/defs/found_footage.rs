use crate::helpers::*;
use crate::ids::FOUND_FOOTAGE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Found Footage: You may look at face-down creatures your opponents control any time.
// {2}, Sacrifice this artifact: Surveil 2, then draw a card. (To surveil 2, look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FOUND_FOOTAGE, "Found Footage", "{1}")
        .with_subtypes(&["Clue"])
        .with_ability(Ability::Static(StaticAbility::MayLookAt(
            ObjectFilter::creature().face_down(true).opponent_controls(),
        )))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![Effect::surveil(2), Effect::draw(1)]),
            )
            .with_text("{2}, Sacrifice this artifact: Surveil 2, then draw a card."),
        )
}
