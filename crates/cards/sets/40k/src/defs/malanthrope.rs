use crate::helpers::*;
use crate::ids::MALANTHROPE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Malanthrope: Flying
// Scavenge the Dead — When this creature enters, exile target player's graveyard. Put a +1/+1 counter on this creature for each creature card exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MALANTHROPE, "Malanthrope", "{1}{G}{U}", &["Tyranid"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard().controlled_by_target(0))).named("exiled"),
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: count(ObjectFilter::card_in_exile().with_type(CardType::Creature).among(Objects::named("exiled"))),
                    },
                ]),
            )
            .with_text("Scavenge the Dead — When this creature enters, exile target player's graveyard. Put a +1/+1 counter on this creature for each creature card exiled this way."),
        )
}
