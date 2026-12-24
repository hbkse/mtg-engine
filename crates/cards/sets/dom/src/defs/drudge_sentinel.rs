use crate::helpers::*;
use crate::ids::DRUDGE_SENTINEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Drudge Sentinel: {3}: Tap this creature. It gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRUDGE_SENTINEL,
        "Drudge Sentinel",
        "{2}{B}",
        &["Skeleton", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            Effect::seq(vec![
                Effect::Tap(Objects::This),
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            ]),
        )
        .with_text("{3}: Tap this creature. It gains indestructible until end of turn."),
    )
}
