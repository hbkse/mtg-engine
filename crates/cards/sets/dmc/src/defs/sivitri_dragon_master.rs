use crate::ids::SIVITRI_DRAGON_MASTER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Sivitri, Dragon Master: +1: Until your next turn, creatures can't attack you or planeswalkers you control unless their controller pays 2 life for each of those creatures.
// −3: Search your library for a Dragon card, reveal it, put it into your hand, then shuffle.
// −7: Destroy all non-Dragon creatures.
// Sivitri, Dragon Master can be your commander.
// "Can be your commander" (rule 903.3) is deck construction: nothing to play.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(SIVITRI_DRAGON_MASTER, "Sivitri, Dragon Master", "{2}{U}{B}", "Sivitri", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                // Rules 508.1h, 611.2c: a rule for you, not for the creatures
                // there are now.
                Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::cost_to_attack(
                        ObjectFilter::creature(),
                        Who::You,
                        ManaCost::default(),
                    )
                    .or_planeswalkers()
                    .with_other_costs(vec![Cost::PayLife(2)]),
                ))),
            )
            .with_text("+1: Until your next turn, creatures can't attack you or planeswalkers you control unless their controller pays 2 life for each of those creatures."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Dragon"),
                    1,
                    CardDestination::Hand,
                ),
            )
            .with_text("−3: Search your library for a Dragon card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().not_subtype("Dragon"),
                )),
            )
            .with_text("−7: Destroy all non-Dragon creatures."),
        )
}
