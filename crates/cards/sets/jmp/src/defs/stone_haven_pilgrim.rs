use crate::helpers::*;
use crate::ids::STONE_HAVEN_PILGRIM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Stone Haven Pilgrim: Whenever this creature attacks, if you control an artifact or enchantment, this creature gets +1/+1 and gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STONE_HAVEN_PILGRIM, "Stone Haven Pilgrim", "{1}{W}", &["Kor", "Cleric"], 2, 2).with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            you_control_one(artifact_or_enchantment()),
            vec![],
            pump_and_grant(Objects::This, 1, 1, Keyword::Lifelink),
        )
        .with_text("Whenever this creature attacks, if you control an artifact or enchantment, this creature gets +1/+1 and gains lifelink until end of turn."),
    )
}
