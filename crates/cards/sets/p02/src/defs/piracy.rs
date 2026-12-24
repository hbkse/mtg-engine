use crate::ids::PIRACY;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Piracy: Until end of turn, you may tap lands you don't control for mana. Spend this mana only to cast spells.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PIRACY, "Piracy", "{U}{U}").spell(
        vec![],
        // Rules 602.1b / 106.12.
        Effect::this_turn_only(StaticAbility::TapForMana {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .opponent_controls(),
            spells_only: true,
        }),
    )
}
