use crate::helpers::*;
use crate::ids::SANDSTORM_SALVAGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sandstorm Salvager: When this creature enters, create a 3/3 colorless Golem artifact creature token.
// {2}, {T}: Put a +1/+1 counter on each creature token you control. They gain trample until end of turn.
pub fn card() -> CardDefinition {
    let tokens = || ObjectFilter::creature().you_control().token(true);
    CardDefinition::creature(
        SANDSTORM_SALVAGER,
        "Sandstorm Salvager",
        "{2}{G}",
        &["Human", "Artificer"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("big", token_ids::GOLEM_3_3_COLORLESS_ARTIFACT), 1),
        )
        .with_text("When this creature enters, create a 3/3 colorless Golem artifact creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::Matching(tokens())),
                Effect::gain_keyword(Objects::Matching(tokens()), Keyword::Trample),
            ]),
        )
        .with_text("{2}, {T}: Put a +1/+1 counter on each creature token you control. They gain trample until end of turn."),
    )
}
