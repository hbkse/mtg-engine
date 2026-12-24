use crate::helpers::*;
use crate::ids::CURSE_OF_THE_RESTLESS_DEAD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Curse of the Restless Dead: Enchant player
// Whenever a land enchanted player controls enters, you create a 2/2 black Zombie creature token with decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_THE_RESTLESS_DEAD,
        "Curse of the Restless Dead",
        "{2}{B}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .controlled_by_enchanted_player(),
            ),
            vec![],
            Effect::create_tokens(token("mic", token_ids::ZOMBIE_2_2_BLACK_DECAYED), 1),
        )
        .with_text("Whenever a land enchanted player controls enters, you create a 2/2 black Zombie creature token with decayed."),
    )
}
