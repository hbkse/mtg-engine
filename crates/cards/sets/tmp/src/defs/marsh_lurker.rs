use crate::ids::MARSH_LURKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Marsh Lurker: Sacrifice a Swamp: This creature gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARSH_LURKER, "Marsh Lurker", "{3}{B}", &["Beast"], 3, 2).with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Swamp").you_control(),
            )],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Fear),
        )
        .with_text("Sacrifice a Swamp: This creature gains fear until end of turn."),
    )
}
