use crate::helpers::*;
use crate::ids::RESERVOIR_KRAKEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Reservoir Kraken: Trample, ward {2}
// At the beginning of each combat, if this creature is untapped, any opponent may tap an untapped creature they control. If they do, tap this creature and create a 1/1 blue Fish creature token with "This token can't be blocked."
pub fn card() -> CardDefinition {
    CardDefinition::creature(RESERVOIR_KRAKEN, "Reservoir Kraken", "{2}{U}{U}", &["Kraken"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().tapped(false),
                },
                vec![],
                // Rule 608.2d: the opponent makes the choice as it resolves.
                Effect::ChosenBy {
                    chooser: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::choose_objects(
                                PlayerRef::EachOpponent,
                                ObjectFilter::creature().opponent_controls().tapped(false),
                                1,
                            ).named("chosen"),
                            Effect::Tap(Objects::named("chosen")),
                            Effect::when(
                                Condition::AmountAtLeast {
                                    amount: count(ObjectFilter::creature().among(Objects::named("chosen"))),
                                    n: 1,
                                },
                                Effect::seq(vec![
                                    Effect::Tap(Objects::This),
                                    Effect::create_tokens(
                                        token(
                                            "snc",
                                            token_ids::FISH_1_1_BLUE_THIS_CREATURE_CANT_BE,
                                        ),
                                        1,
                                    ),
                                ]),
                            ),
                        ])),
                    }),
                },
            )
            .with_text("At the beginning of each combat, if this creature is untapped, any opponent may tap an untapped creature they control. If they do, tap this creature and create a 1/1 blue Fish creature token with \"This token can't be blocked.\""),
        )
}
