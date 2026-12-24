use crate::helpers::*;
use crate::ids::GLORY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Glory: Flying
// {2}{W}: Choose a color. Creatures you control gain protection from the chosen color until end of turn. Activate only if this card is in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLORY, "Glory", "{3}{W}{W}", &["Incarnation"], 3, 3)
    .with_keywords(&[Keyword::Flying])
    .with_ability(graveyard_ability(vec![mana("{2}{W}")], gains_protection_from_chosen_color(Objects::Matching(creatures_you_control())), None, "{2}{W}: Choose a color. Creatures you control gain protection from the chosen color until end of turn. Activate only if this card is in your graveyard."))
}
