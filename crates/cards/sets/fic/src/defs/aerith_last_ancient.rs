use crate::helpers::*;
use crate::ids::AERITH_LAST_ANCIENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aerith, Last Ancient: Lifelink
// Raise — At the beginning of your end step, if you gained life this turn, return target creature card from your graveyard to your hand. If you gained 7 or more life this turn, return that card to the battlefield instead.
pub fn card() -> CardDefinition {
    let gained = |n: i32| Condition::AmountAtLeast {
        amount: Amount::life_gained_this_turn(),
        n,
    };
    CardDefinition::creature(AERITH_LAST_ANCIENT, "Aerith, Last Ancient", "{2}{G}{W}", &["Human", "Cleric", "Druid"], 3, 5)
        .legendary()
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            // Rule 603.4 for the first "if"; the second is judged only as
            // the ability resolves (its ruling).
            Ability::triggered_if(
                Trigger::your_end_step(),
                gained(1),
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::if_else(
                    gained(7),
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            )
            .with_text("Raise — At the beginning of your end step, if you gained life this turn, return target creature card from your graveyard to your hand. If you gained 7 or more life this turn, return that card to the battlefield instead."),
        )
}
