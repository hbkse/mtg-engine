use crate::helpers::*;
use crate::ids::FISTS_OF_FLAME;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fists of Flame: Draw a card. Until end of turn, target creature gains trample and gets +1/+0 for each card you've drawn this turn. (A creature with trample can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FISTS_OF_FLAME, "Fists of Flame", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::draw(1),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::cards_drawn_this_turn(),
                toughness: Amount::Fixed(0),
            },
        ]),
    )
}
