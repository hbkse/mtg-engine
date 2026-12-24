use crate::helpers::*;
use crate::ids::GREY_HOST_REINFORCEMENTS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grey Host Reinforcements: Flying, ward {3}
// When this creature enters, exile target player's graveyard. Put a number of +1/+1 counters on this creature equal to the number of creature cards exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GREY_HOST_REINFORCEMENTS, "Grey Host Reinforcements", "{3}{W}", &["Spirit", "Soldier"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::ward("{3}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard().controlled_by_target(0),
                    ))
                    .named("exiled"),
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: count(
                            ObjectFilter::card_in_exile()
                                .with_type(CardType::Creature)
                                .among(Objects::named("exiled")),
                        ),
                    },
                ]),
            )
            .with_text("When this creature enters, exile target player's graveyard. Put a number of +1/+1 counters on this creature equal to the number of creature cards exiled this way."),
        )
}
