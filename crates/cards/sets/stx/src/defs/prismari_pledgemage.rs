use crate::helpers::*;
use crate::ids::PRISMARI_PLEDGEMAGE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Prismari Pledgemage: Defender
// Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRISMARI_PLEDGEMAGE, "Prismari Pledgemage", "{U/R}{U/R}", &["Orc", "Wizard"], 3, 3)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                magecraft(),
                vec![],
                // Rule 702.3b.
                Effect::gain_ability(
                    Objects::This,
                    Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                        filter: ObjectFilter::attached_self(),
                    }),
                ),
            )
            .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature can attack this turn as though it didn't have defender."),
        )
}
