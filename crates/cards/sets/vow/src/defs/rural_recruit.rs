use crate::helpers::token;
use crate::ids::RURAL_RECRUIT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rural Recruit: Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
// When this creature enters, create a 3/1 green Boar creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RURAL_RECRUIT,
        "Rural Recruit",
        "{3}{G}",
        &["Human", "Peasant"],
        1,
        1,
    )
    .with_ability(Ability::training())
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("vow", token_ids::BOAR_3_1_GREEN),
            1,
        ))
        .with_text("When this creature enters, create a 3/1 green Boar creature token."),
    )
}
