use crate::helpers::*;
use crate::ids::WAR_ROOM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// War Room: {T}: Add {C}.
// {3}, {T}, Pay life equal to the number of colors in your commanders' color identity: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(WAR_ROOM, "War Room")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        // Rule 903.4f: without a commander, the cost can't be paid.
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::PayLifeForCommanderColors],
                vec![],
                Effect::draw(1),
            )
            .with_text("{3}, {T}, Pay life equal to the number of colors in your commanders' color identity: Draw a card."),
        )
}
