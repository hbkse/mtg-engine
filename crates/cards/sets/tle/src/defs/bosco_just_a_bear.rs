use crate::helpers::*;
use crate::ids::BOSCO_JUST_A_BEAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bosco, Just a Bear: When Bosco enters, create a Food token for each legendary creature you control. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// {2}{G}, Sacrifice a Food: Put two +1/+1 counters on Bosco. He gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOSCO_JUST_A_BEAR,
        "Bosco, Just a Bear",
        "{4}{G}",
        &["Bear"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("tla", token_ids::FOOD),
                count(creatures_you_control().supertype(Supertype::Legendary)),
            ),
        )
        .with_text("When Bosco enters, create a Food token for each legendary creature you control."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{G}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(2),
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            ]),
        )
        .with_text("{2}{G}, Sacrifice a Food: Put two +1/+1 counters on Bosco. He gains trample until end of turn."),
    )
}
