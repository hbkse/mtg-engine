use crate::helpers::*;
use crate::ids::ASSASSIN_INITIATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Assassin Initiate: {1}: This creature gains your choice of flying, deathtouch, or lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASSASSIN_INITIATE, "Assassin Initiate", "{B}", &["Human", "Assassin"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(Objects::This, Keyword::Flying),
                Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
                Effect::gain_keyword(Objects::This, Keyword::Lifelink),
            ]),
        )
        .with_text("{1}: This creature gains your choice of flying, deathtouch, or lifelink until end of turn."),
    )
}
