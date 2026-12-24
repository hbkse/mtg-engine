use crate::helpers::*;
use crate::ids::MIRELURK_QUEEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Mirelurk Queen: Vigilance
// When this creature enters, target player gets two rad counters.
// Whenever one or more nonland cards are milled, draw a card, then put a +1/+1 counter on this creature. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRELURK_QUEEN, "Mirelurk Queen", "{4}{U}", &["Crab", "Mutant"], 4, 4)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![TargetSpec::player()], Effect::rad_counters(PlayerRef::Target(0), 2))
                .with_text("When this creature enters, target player gets two rad counters."),
        )
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::OneOrMore(EventFilter::milled(
                    Who::Any,
                    ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                )),
                vec![],
                Effect::seq(vec![Effect::draw(1), plus_one_counter(Objects::This)]),
            )
            .with_text("Whenever one or more nonland cards are milled, draw a card, then put a +1/+1 counter on this creature. This ability triggers only once each turn."),
        )
}
