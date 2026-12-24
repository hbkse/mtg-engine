use crate::helpers::*;
use crate::ids::TOXIN_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Toxin Sliver: Whenever a Sliver deals combat damage to a creature, destroy that creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOXIN_SLIVER, "Toxin Sliver", "{3}{B}", &["Sliver"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(of_type("Sliver"), Some(true), DamageRecipient::Creature),
                vec![],
                Effect::destroy_no_regeneration(Objects::Triggering),
            )
            .with_text("Whenever a Sliver deals combat damage to a creature, destroy that creature. It can't be regenerated."),
        )
}
