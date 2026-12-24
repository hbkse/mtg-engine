use crate::helpers::*;
use crate::ids::WILY_BANDAR;
use mtg_engine_core::ability::{Ability, Keyword::Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Wily Bandar: {2}{G}: This creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILY_BANDAR, "Wily Bandar", "{G}", &["Cat", "Monkey"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}")],
                vec![],
                Effect::gain_keyword(Objects::This, Indestructible),
            )
            .with_text("{2}{G}: This creature gains indestructible until end of turn. (Damage and effects that say \"destroy\" don't destroy it.)"),
        )
}
