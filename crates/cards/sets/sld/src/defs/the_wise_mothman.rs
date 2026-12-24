use crate::helpers::*;
use crate::ids::THE_WISE_MOTHMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// The Wise Mothman: Flying
// Whenever The Wise Mothman enters or attacks, each player gets a rad counter.
// Whenever one or more nonland cards are milled, put a +1/+1 counter on each of up to X target creatures, where X is the number of nonland cards milled this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_WISE_MOTHMAN, "The Wise Mothman", "{1}{B}{G}{U}", &["Insect", "Mutant"], 3, 3).legendary().with_keywords(&[Keyword::Flying]).with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]), vec![], Effect::rad_counters(PlayerRef::EachPlayer, 1)).with_text("Whenever The Wise Mothman enters or attacks, each player gets a rad counter.")).with_ability(Ability::triggered(Trigger::OneOrMore(EventFilter::milled(Who::Any, ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land))), vec![TargetSpec::creature().up_to(Amount::EventAmount)], plus_one(Objects::EachTarget, 1)).with_text("Whenever one or more nonland cards are milled, put a +1/+1 counter on each of up to X target creatures, where X is the number of nonland cards milled this way."))
}
