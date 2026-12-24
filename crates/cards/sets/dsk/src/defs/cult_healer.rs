use crate::helpers::*;
use crate::ids::CULT_HEALER;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Cult Healer: Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this creature gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CULT_HEALER, "Cult Healer", "{2}{W}", &["Human", "Doctor"], 3, 3)
        .with_ability(
            Ability::triggered(
                eerie(),
                vec![],
                Effect::gain_keyword(Objects::This, Lifelink),
            )
            .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this creature gains lifelink until end of turn."),
        )
}
