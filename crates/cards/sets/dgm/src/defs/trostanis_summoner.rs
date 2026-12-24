use crate::helpers::*;
use crate::ids::TROSTANIS_SUMMONER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Trostani's Summoner: When this creature enters, create a 2/2 white Knight creature token with vigilance, a 3/3 green Centaur creature token, and a 4/4 green Rhino creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TROSTANIS_SUMMONER, "Trostani's Summoner", "{5}{G}{W}", &["Elf", "Shaman"], 1, 1).with_ability(
        Ability::when_enters(Effect::create_together(vec![
            Effect::create_tokens(token("dgm", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 1),
            Effect::create_tokens(token("dgm", token_ids::CENTAUR_3_3_GREEN), 1),
            Effect::create_tokens(token("dgm", token_ids::RHINO), 1),
        ]))
        .with_text("When this creature enters, create a 2/2 white Knight creature token with vigilance, a 3/3 green Centaur creature token, and a 4/4 green Rhino creature token with trample."),
    )
}
