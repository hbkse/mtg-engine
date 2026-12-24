use crate::ids::GOBLIN_MASKMAKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Goblin Maskmaker: Whenever this creature attacks, face-down spells you cast this turn cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_MASKMAKER,
        "Goblin Maskmaker",
        "{R}",
        &["Goblin", "Citizen"],
        1,
        2,
    )
    .with_ability(
        Ability::when_attacks(
            // Rule 611.2c: it applies to spells cast later this turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CostReduction {
                    spells: ObjectFilter::spell().face_down(true),
                    amount: 1,
                    per: None,
                })]),
        )
        .with_text("Whenever this creature attacks, face-down spells you cast this turn cost {1} less to cast."),
    )
}
