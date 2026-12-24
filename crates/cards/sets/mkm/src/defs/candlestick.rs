use crate::helpers::clue_draw;
use crate::ids::CANDLESTICK;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Candlestick: Equipped creature gets +1/+1 and has "Whenever this creature attacks, surveil 2." (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// {2}, Sacrifice this Equipment: Draw a card.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CANDLESTICK, "Candlestick", "{U}", "{2}")
        .with_subtypes(&["Clue", "Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(Trigger::this_attacks(), vec![], Effect::surveil(2))
                    .with_text("Whenever this creature attacks, surveil 2."),
            ),
        }))
        .with_ability(clue_draw("Equipment"))
}
