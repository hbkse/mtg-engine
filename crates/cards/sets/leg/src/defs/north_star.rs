use crate::helpers::*;
use crate::ids::NORTH_STAR;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// North Star: {4}, {T}: For one spell this turn, you may spend mana as though it were mana of any type to pay that spell's mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NORTH_STAR, "North Star", "{4}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::player_gets(PlayerRef::Controller, StaticAbility::AnyTypeForOneManaCost),
        )
        .with_text("{4}, {T}: For one spell this turn, you may spend mana as though it were mana of any type to pay that spell's mana cost."),
    )
}
