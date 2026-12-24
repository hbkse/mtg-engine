use crate::helpers::*;
use crate::ids::RASPUTIN_THE_ONEIROMANCER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Rasputin, the Oneiromancer: When Rasputin enters, put a dream counter on it for each opponent you have. Each opponent creates a 1/1 red Goblin creature token.
// {T}, Remove one or more dream counters from Rasputin: Add that much {C}.
// {T}, Remove a dream counter from Rasputin: Create a 2/2 white Knight creature token with protection from red.
pub fn card() -> CardDefinition {
    let dream = || named("dream");
    CardDefinition::creature(
        RASPUTIN_THE_ONEIROMANCER,
        "Rasputin, the Oneiromancer",
        "{1}{W}{U}",
        &["Human", "Wizard"],
        4,
        1,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // One opponent (two players).
            put_counters(Objects::This, dream(), 1),
            Effect::create_tokens_for(
                PlayerRef::EachOpponent,
                token("dmu", token_ids::GOBLIN_1_1_RED),
                Amount::Fixed(1),
            ),
        ]))
        .with_text("When Rasputin enters, put a dream counter on it for each opponent you have. Each opponent creates a 1/1 red Goblin creature token."),
    )
    // Rules 107.3a, 602.2b: the number removed is announced as X.
    .with_ability(
        mana_ability(
            vec![Cost::Tap, Cost::RemoveXCounters(dream())],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Colorless],
                count: Amount::X,
            }),
        )
        .x_at_least(1),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: dream(),
                    count: 1,
                },
            ],
            vec![],
            Effect::create_tokens(
                token("dmu", token_ids::KNIGHT_2_2_WHITE_PROTECTION_FROM_RED),
                1,
            ),
        )
        .with_text("{T}, Remove a dream counter from Rasputin: Create a 2/2 white Knight creature token with protection from red."),
    )
}
