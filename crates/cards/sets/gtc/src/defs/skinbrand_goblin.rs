use crate::helpers::*;
use crate::ids::SKINBRAND_GOBLIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
// Skinbrand Goblin: Bloodrush — {R}, Discard this card: Target attacking creature gets +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKINBRAND_GOBLIN, "Skinbrand Goblin", "{1}{R}", &["Goblin", "Warrior"], 2, 1)
    .with_ability(bloodrush(
        "{R}",
        Effect::pump(0, 2, 1),
        "Bloodrush — {R}, Discard this card: Target attacking creature gets +2/+1 until end of turn.",
    ))
}
