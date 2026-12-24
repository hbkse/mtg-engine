use crate::helpers::*;
use crate::ids::STORMBEACON_BLADE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Stormbeacon Blade: Equipped creature gets +3/+0.
// Whenever equipped creature attacks, draw a card if you control three or more attacking creatures.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(STORMBEACON_BLADE, "Stormbeacon Blade", "{1}{W}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::when(
                    control_at_least(ObjectFilter::creature().attacking(), 3),
                    Effect::draw(1),
                ),
            )
            .with_text("Whenever equipped creature attacks, draw a card if you control three or more attacking creatures."),
        )
}
