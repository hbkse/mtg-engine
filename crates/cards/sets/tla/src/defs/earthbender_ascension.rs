use crate::helpers::*;
use crate::ids::EARTHBENDER_ASCENSION;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Earthbender Ascension: When this enchantment enters, earthbend 2. Then search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Landfall — Whenever a land you control enters, put a quest counter on this enchantment. When you do, if it has four or more quest counters on it, put a +1/+1 counter on target creature you control. It gains trample until end of turn.
pub fn card() -> CardDefinition {
    let four_quest = || Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(named("quest")),
        },
        n: 4,
    };
    CardDefinition::enchantment(EARTHBENDER_ASCENSION, "Earthbender Ascension", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![land_you_control()],
                Effect::seq(vec![
                    Effect::earthbend(0, 2),
                    search_basic_lands(1, CardDestination::BattlefieldTapped),
                ]),
            )
            .with_text("When this enchantment enters, earthbend 2. Then search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("quest"), 1),
                    // Rules 603.12, 603.4: a reflexive trigger with an
                    // intervening "if", checked as it triggers and as it
                    // resolves.
                    Effect::when(
                        four_quest(),
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::creature().you_control()],
                            effect: Box::new(Effect::when(
                                four_quest(),
                                Effect::seq(vec![
                                    plus_counter(0),
                                    Effect::gain_keyword(Objects::Target(0), Trample),
                                ]),
                            )),
                        },
                    ),
                ]),
            )
            .with_text("Landfall — Whenever a land you control enters, put a quest counter on this enchantment. When you do, if it has four or more quest counters on it, put a +1/+1 counter on target creature you control. It gains trample until end of turn."),
        )
}
