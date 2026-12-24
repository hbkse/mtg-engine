use crate::helpers::*;
use crate::ids::BALLROOM_BRAWLERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ballroom Brawlers: Whenever this creature attacks, this creature and up to one other target creature you control both gain your choice of first strike or lifelink until end of turn.
pub fn card() -> CardDefinition {
    // The choice is made once for both creatures.
    let both_gain = |keyword: Keyword| {
        Effect::seq(vec![
            Effect::gain_keyword(Objects::This, keyword),
            Effect::gain_keyword(Objects::Target(0), keyword),
        ])
    };
    CardDefinition::creature(
        BALLROOM_BRAWLERS,
        "Ballroom Brawlers",
        "{3}{W}{W}",
        &["Human", "Warrior"],
        3,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control().other()).optional()],
            Effect::ChoiceOf(vec![
                both_gain(Keyword::FirstStrike),
                both_gain(Keyword::Lifelink),
            ]),
        )
        .with_text("Whenever this creature attacks, this creature and up to one other target creature you control both gain your choice of first strike or lifelink until end of turn."),
    )
}
