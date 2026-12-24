use crate::helpers::*;
use crate::ids::STANGG;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Stangg: When Stangg enters, create Stangg Twin, a legendary 3/4 red and green Human Warrior creature token. Exile that token when Stangg leaves the battlefield. Sacrifice Stangg when that token leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STANGG, "Stangg", "{4}{R}{G}", &["Human", "Warrior"], 3, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("dmu", token_ids::STANGG_TWIN), 1).named("twin"),
                    Effect::delayed(
                        DelayedAt::LeavesBattlefield {
                            target: Objects::This,
                            to_graveyard: true,
                            to_exile: true,
                            elsewhere: true,
                        },
                        Effect::exile(Objects::named("twin")),
                    ),
                    Effect::delayed(
                        DelayedAt::LeavesBattlefield {
                            target: Objects::named("twin"),
                            to_graveyard: true,
                            to_exile: true,
                            elsewhere: true,
                        },
                        Effect::sacrifice(Objects::This),
                    ),
                ]),
            )
            .with_text("When Stangg enters, create Stangg Twin, a legendary 3/4 red and green Human Warrior creature token. Exile that token when Stangg leaves the battlefield. Sacrifice Stangg when that token leaves the battlefield."),
        )
}
