use crate::ids::HORROR_OF_HORRORS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Horror of Horrors: Sacrifice a Swamp: Regenerate target black creature. (The next time that creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HORROR_OF_HORRORS, "Horror of Horrors", "{3}{B}{B}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Swamp").you_control(),
            )],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Black),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("Sacrifice a Swamp: Regenerate target black creature."),
    )
}
