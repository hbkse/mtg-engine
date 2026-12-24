use crate::ids::BARK_KNUCKLE_BOXER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Bark-Knuckle Boxer: Whenever you expend 4, this creature gains indestructible until end of turn. (You expend 4 as you spend your fourth total mana to cast spells during a turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARK_KNUCKLE_BOXER,
        "Bark-Knuckle Boxer",
        "{1}{G}",
        &["Raccoon", "Berserker"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::expend(Who::You, 4),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text("Whenever you expend 4, this creature gains indestructible until end of turn."),
    )
}
