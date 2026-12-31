use crate::helpers::*;
use crate::ids::CRIMINAL_ENTERPRISE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Criminal Enterprise: When this enchantment enters, create a 2/1 black Villain creature token with menace. (It can't be blocked except by two or more creatures.)
// Whenever a Villain you control dies, this enchantment deals 1 damage to each opponent and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRIMINAL_ENTERPRISE, "Criminal Enterprise", "{2}{B}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("msc", token_ids::VILLAIN), 1))
                .with_text("When this enchantment enters, create a 2/1 black Villain creature token with menace."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().subtype("Villain").you_control()),
                vec![],
                ping_each_opponent_and_gain(),
            )
            .with_text("Whenever a Villain you control dies, this enchantment deals 1 damage to each opponent and you gain 1 life."),
        )
}
