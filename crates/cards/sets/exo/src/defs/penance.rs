use crate::ids::PENANCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Penance: Put a card from your hand on top of your library: The next time a black or red source of your choice would deal damage this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PENANCE, "Penance", "{2}{W}")
        // Rules 615.8 / 609.7: whatever it would deal damage to.
        .with_ability(
            Ability::activated(
                vec![Cost::put_on_top_of_library(
                    ObjectFilter::card_in_hand().you_own(),
                    1,
                )],
                vec![],
                DamageShield::dealt_by(Objects::This)
                    .next_time()
                    .from_chosen_source(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .color(Color::Black)
                            .color(Color::Red),
                    ),
            )
            .with_text("Put a card from your hand on top of your library: The next time a black or red source of your choice would deal damage this turn, prevent that damage."),
        )
}
