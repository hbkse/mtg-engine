use crate::ids::GABRIEL_ANGELFIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};

// Gabriel Angelfire: At the beginning of your upkeep, choose flying, first strike, trample, or rampage 3. Gabriel Angelfire gains that ability until your next upkeep.
pub fn card() -> CardDefinition {
    let gains = |ability| Effect::gain_ability(Objects::This, ability);
    CardDefinition::creature(
        GABRIEL_ANGELFIRE,
        "Gabriel Angelfire",
        "{3}{G}{G}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::UntilYourNextUpkeep,
                effect: Box::new(Effect::ChoiceOf(vec![
                    gains(Ability::Keyword(Keyword::Flying)),
                    gains(Ability::Keyword(Keyword::FirstStrike)),
                    gains(Ability::Keyword(Keyword::Trample)),
                    gains(Ability::rampage(3)),
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, choose flying, first strike, trample, or rampage 3. Gabriel Angelfire gains that ability until your next upkeep."),
    )
}
