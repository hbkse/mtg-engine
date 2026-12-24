use crate::helpers::*;
use crate::ids::THE_LAST_RIDE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Last Ride: The Last Ride gets -X/-X, where X is your life total.
// {2}{B}, Pay 2 life: Draw a card.
// Crew 2
pub fn card() -> CardDefinition {
    let minus_life = || Amount::Scaled(Box::new(Amount::LifeOf(PlayerRef::Controller)), -1);
    CardDefinition::artifact(THE_LAST_RIDE, "The Last Ride", "{B}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(13, 13)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: minus_life(),
            toughness: minus_life(),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::PayLife(2)],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}{B}, Pay 2 life: Draw a card."),
        )
        .with_ability(Ability::crew(2))
}
