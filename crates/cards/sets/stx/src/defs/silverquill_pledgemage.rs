use crate::helpers::*;
use crate::ids::SILVERQUILL_PLEDGEMAGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Silverquill Pledgemage: Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gains your choice of flying or lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVERQUILL_PLEDGEMAGE, "Silverquill Pledgemage", "{1}{W/B}{W/B}", &["Vampire", "Cleric"], 3, 1)
        .with_ability(
            Ability::triggered(
                magecraft(),
                vec![],
                Effect::ChoiceOf(vec![
                    Effect::gain_keyword(Objects::This, Keyword::Flying),
                    Effect::gain_keyword(Objects::This, Keyword::Lifelink),
                ]),
            )
            .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gains your choice of flying or lifelink until end of turn."),
        )
}
