use crate::helpers::*;
use crate::ids::PINK_HORROR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect};
use mtg_engine_core::target::TargetSpec;

// Pink Horror: Coruscating Flames — Whenever you cast an instant or sorcery spell, this creature deals 2 damage to any target.
// Split — When this creature dies, create two 2/2 blue and red Demon Horror creature tokens named Blue Horror with "Whenever you cast an instant or sorcery spell, this token deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::creature(PINK_HORROR, "Pink Horror", "{3}{U}{R}", &["Demon", "Horror"], 4, 4)
        .with_ability(
            Ability::triggered(Trigger::you_cast(instant_or_sorcery_spell()), vec![TargetSpec::any_target()], Effect::damage(2, DamageTo::Target(0)))
                .with_text("Coruscating Flames — Whenever you cast an instant or sorcery spell, this creature deals 2 damage to any target."),
        )
        .with_ability(Ability::when_dies(Effect::create_tokens(token("40k", token_ids::BLUE_HORROR), 2)).with_text("Split — When this creature dies, create two 2/2 blue and red Demon Horror creature tokens named Blue Horror with \"Whenever you cast an instant or sorcery spell, this token deals 1 damage to any target.\""))
}
