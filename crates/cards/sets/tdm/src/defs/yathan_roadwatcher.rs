use crate::helpers::*;
use crate::ids::YATHAN_ROADWATCHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Yathan Roadwatcher: When this creature enters, if you cast it, mill four cards. When you do, return target creature card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YATHAN_ROADWATCHER,
        "Yathan Roadwatcher",
        "{1}{W}{B}{G}",
        &["Human", "Scout"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: 4.into(),
                }.named("milled"),
                // Rule 603.12: a reflexive trigger, only if cards were milled.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("milled"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            creature_card_in_your_graveyard().max_mana_value(3),
                        )],
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        }),
                    },
                ),
            ]),
        )
        .with_text("When this creature enters, if you cast it, mill four cards. When you do, return target creature card with mana value 3 or less from your graveyard to the battlefield."),
    )
}
