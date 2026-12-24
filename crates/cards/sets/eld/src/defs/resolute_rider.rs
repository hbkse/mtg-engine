use crate::helpers::*;
use crate::ids::RESOLUTE_RIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Resolute Rider: {W/B}{W/B}: This creature gains lifelink until end of turn.
// {W/B}{W/B}{W/B}: This creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESOLUTE_RIDER,
        "Resolute Rider",
        "{W/B}{W/B}{W/B}{W/B}",
        &["Human", "Knight"],
        4,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W/B}{W/B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Lifelink),
        )
        .with_text("{W/B}{W/B}: This creature gains lifelink until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W/B}{W/B}{W/B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text("{W/B}{W/B}{W/B}: This creature gains indestructible until end of turn. (Damage and effects that say \"destroy\" don't destroy it.)"),
    )
}
