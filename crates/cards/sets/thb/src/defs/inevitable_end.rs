use crate::ids::INEVITABLE_END;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Inevitable End: Enchant creature
// Enchanted creature has "At the beginning of your upkeep, sacrifice a creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INEVITABLE_END,
        "Inevitable End",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice a creature."),
        ),
    }))
}
