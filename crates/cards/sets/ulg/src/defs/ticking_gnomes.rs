use crate::ids::TICKING_GNOMES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ticking Gnomes: Echo {3} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// Sacrifice this creature: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TICKING_GNOMES, "Ticking Gnomes", "{3}", &["Gnome"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(Ability::echo("{3}"))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("Sacrifice this creature: It deals 1 damage to any target."),
        )
}
