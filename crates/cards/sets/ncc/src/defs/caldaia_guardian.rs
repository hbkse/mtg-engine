use crate::helpers::*;
use crate::ids::CALDAIA_GUARDIAN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Caldaia Guardian: Whenever this creature or another creature you control with mana value 4 or greater dies, create two 1/1 green and white Citizen creature tokens.
// Blitz {2}{G} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CALDAIA_GUARDIAN, "Caldaia Guardian", "{3}{G}", &["Human", "Soldier"], 4, 3)
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    creatures_you_control().min_mana_value(4),
                ])),
                vec![],
                Effect::create_tokens(token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN), 2),
            )
            .with_text("Whenever this creature or another creature you control with mana value 4 or greater dies, create two 1/1 green and white Citizen creature tokens."),
        )
        .blitz("{2}{G}")
}
