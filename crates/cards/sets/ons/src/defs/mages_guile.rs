use crate::ids::MAGES_GUILE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mage's Guile: Target creature gains shroud until end of turn. (It can't be the target of spells or abilities.)
// Cycling {U} ({U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGES_GUILE, "Mage's Guile", "{1}{U}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Shroud),
        )
        .with_ability(Ability::cycling("{U}"))
}
