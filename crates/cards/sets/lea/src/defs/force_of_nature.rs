use crate::helpers::*;
use crate::ids::FORCE_OF_NATURE;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};

// Force of Nature: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// At the beginning of your upkeep, this creature deals 8 damage to you unless you pay {G}{G}{G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORCE_OF_NATURE,
        "Force of Nature",
        "{2}{G}{G}{G}{G}",
        &["Elemental"],
        8,
        8,
    )
    .with_keywords(&[Trample])
    .with_ability(
        // Rule 118.12: "unless you pay".
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}{G}{G}{G}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(8),
                })),
            },
        )
        .with_text("At the beginning of your upkeep, this creature deals 8 damage to you unless you pay {G}{G}{G}{G}."),
    )
}
