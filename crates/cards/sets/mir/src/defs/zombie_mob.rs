use crate::helpers::*;
use crate::ids::ZOMBIE_MOB;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Zombie Mob: This creature enters with a +1/+1 counter on it for each creature card in your graveyard.
// When this creature enters, exile all creature cards from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZOMBIE_MOB, "Zombie Mob", "{2}{B}{B}", &["Zombie"], 2, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: count(creature_card_in_your_graveyard()),
            condition: None,
        }))
        .with_ability(
            Ability::when_enters(Effect::exile(Objects::Matching(
                creature_card_in_your_graveyard(),
            )))
            .with_text("When this creature enters, exile all creature cards from your graveyard."),
        )
}
