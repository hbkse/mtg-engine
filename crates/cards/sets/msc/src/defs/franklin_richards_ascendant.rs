use crate::helpers::*;
use crate::ids::FRANKLIN_RICHARDS_ASCENDANT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::turn::Step;

// Franklin Richards, Ascendant: At the beginning of combat on your turn, if you've cast a noncreature spell this turn, discover 6. (Exile cards from the top of your library until you exile a nonland card with mana value 6 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRANKLIN_RICHARDS_ASCENDANT, "Franklin Richards, Ascendant", "{5}{R}", &["Mutant", "Hero"], 6, 6)
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
            vec![],
            Effect::discover(PlayerRef::Controller, Amount::Fixed(6)),
        )
        .with_text("At the beginning of combat on your turn, if you've cast a noncreature spell this turn, discover 6."),
    )
}
