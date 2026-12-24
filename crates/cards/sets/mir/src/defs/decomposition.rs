use crate::helpers::*;
use crate::ids::DECOMPOSITION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, PlayerRef, ResolutionCost, That};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Decomposition: Enchant black creature
// Enchanted creature has "Cumulative upkeep—Pay 1 life." (At the beginning of its controller's upkeep, that player puts an age counter on it, then sacrifices it unless they pay its upkeep cost for each age counter on it.)
// When enchanted creature dies, its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DECOMPOSITION,
        "Decomposition",
        "{1}{G}",
        ObjectFilter::creature().color(Color::Black),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::cumulative_upkeep_with(
            ResolutionCost::Life {
                amount: Amount::Fixed(1),
            },
            "Cumulative upkeep—Pay 1 life.",
        )),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            lose(2, PlayerRef::ControllerOf(That::Triggering)),
        )
        .with_text("When enchanted creature dies, its controller loses 2 life."),
    )
}
