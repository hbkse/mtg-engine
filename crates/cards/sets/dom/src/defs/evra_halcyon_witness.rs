use crate::helpers::*;
use crate::ids::EVRA_HALCYON_WITNESS;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Evra, Halcyon Witness: Lifelink
// {4}: Exchange your life total with Evra's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVRA_HALCYON_WITNESS,
        "Evra, Halcyon Witness",
        "{4}{W}{W}",
        &["Avatar"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::activated(
            vec![mana("{4}")],
            vec![],
            Effect::ExchangeLifeWithPowerToughness {
                player: PlayerRef::Controller,
                what: Objects::This,
                toughness: false,
            },
        )
        .with_text("{4}: Exchange your life total with Evra's power."),
    )
}
