use crate::helpers::*;
use crate::ids::ALBINO_TROLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Albino Troll: Echo {1}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// {1}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALBINO_TROLL, "Albino Troll", "{1}{G}", &["Troll"], 3, 3)
        .with_ability(Ability::echo("{1}{G}"))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}")],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{1}{G}: Regenerate this creature."),
        )
}
