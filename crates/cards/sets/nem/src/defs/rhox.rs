use crate::helpers::*;
use crate::ids::RHOX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;

// Rhox: You may have this creature assign its combat damage as though it weren't blocked.
// {2}{G}: Regenerate this creature. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RHOX, "Rhox", "{4}{G}{G}", &["Rhino", "Beast"], 5, 5)
        .with_ability(assigns_damage_as_though_unblocked())
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{2}{G}").unwrap())],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{2}{G}: Regenerate this creature."),
        )
}
