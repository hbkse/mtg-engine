use crate::helpers::*;
use crate::ids::RADIANT_SOLAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Radiant Solar: Flying, lifelink
// Whenever this creature or another nontoken creature you control enters, venture into the dungeon. (Enter the first room or advance to the next room.)
// {W}, Discard this card: Venture into the dungeon and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RADIANT_SOLAR, "Radiant Solar", "{5}{W}", &["Angel"], 3, 6)
        .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    creatures_you_control().token(false),
                ])),
                vec![],
                Effect::venture(),
            )
            .with_text("Whenever this creature or another nontoken creature you control enters, venture into the dungeon."),
        )
        .with_ability(channel(
            "{W}",
            vec![],
            Effect::seq(vec![Effect::venture(), Effect::gain_life(3)]),
            "{W}, Discard this card: Venture into the dungeon and you gain 3 life.",
        ))
}
