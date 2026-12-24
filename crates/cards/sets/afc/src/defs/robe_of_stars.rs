use crate::helpers::*;
use crate::ids::ROBE_OF_STARS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Robe of Stars: Equipped creature gets +0/+3.
// Astral Projection — {1}{W}: Equipped creature phases out. (Treat it and anything attached to it as though they don't exist until its controller's next turn.)
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ROBE_OF_STARS, "Robe of Stars", "{1}{W}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 3))
        // Rules 702.26b, 702.26g.
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}")],
                vec![],
                Effect::phase_out(Objects::Attached),
            )
            .with_text("Astral Projection — {1}{W}: Equipped creature phases out."),
        )
}
