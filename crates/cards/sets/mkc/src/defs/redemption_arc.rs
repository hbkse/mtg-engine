use crate::helpers::*;
use crate::ids::REDEMPTION_ARC;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Redemption Arc: Enchant creature
// Enchanted creature has indestructible and is goaded. (It attacks each combat if able and attacks a player other than you if able.)
// {1}{W}: Exile enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        REDEMPTION_ARC,
        "Redemption Arc",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::Indestructible,
    ))
    // Rule 701.15b.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::Goaded,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            Effect::exile(Objects::Attached),
        )
        .with_text("{1}{W}: Exile enchanted creature."),
    )
}
