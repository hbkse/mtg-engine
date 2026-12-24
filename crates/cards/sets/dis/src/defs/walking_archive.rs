use crate::helpers::*;
use crate::ids::WALKING_ARCHIVE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Walking Archive: Defender (This creature can't attack.)
// This creature enters with a +1/+1 counter on it.
// At the beginning of each player's upkeep, that player draws a card for each +1/+1 counter on this creature.
// {2}{W}{U}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALKING_ARCHIVE, "Walking Archive", "{3}", &["Golem"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Triggering,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    },
                },
            )
            .with_text("At the beginning of each player's upkeep, that player draws a card for each +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}{U}")],
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("{2}{W}{U}: Put a +1/+1 counter on this creature."),
        )
}
