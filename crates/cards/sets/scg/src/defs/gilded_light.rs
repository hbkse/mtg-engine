use crate::ids::GILDED_LIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gilded Light: You gain shroud until end of turn. (You can't be the target of spells or abilities.)
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GILDED_LIGHT, "Gilded Light", "{1}{W}")
        .spell(
            vec![],
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::you_have(Ability::Keyword(Keyword::Shroud)),
            ),
        )
        .with_ability(Ability::cycling("{2}"))
}
