use crate::helpers::*;
use crate::ids::ROTLUNG_REANIMATOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rotlung Reanimator: Whenever this creature or another Cleric dies, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROTLUNG_REANIMATOR,
        "Rotlung Reanimator",
        "{2}{B}",
        &["Zombie", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .any_of(vec![ObjectFilter::attached_self(), of_type("Cleric")]),
            ),
            vec![],
            Effect::create_tokens(token("ons", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text("Whenever this creature or another Cleric dies, create a 2/2 black Zombie creature token."),
    )
}
