use crate::helpers::*;
use crate::ids::SUNBATHING_ROOTWALLA;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Sunbathing Rootwalla: Domain — {3}{G}: Until end of turn, this creature gets +1/+1 for each basic land type among lands you control. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNBATHING_ROOTWALLA,
        "Sunbathing Rootwalla",
        "{1}{G}",
        &["Lizard"],
        2,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::new(
                vec![mana("{3}{G}")],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: domain(),
                    toughness: domain(),
                },
            )
        })
        .with_text("Domain — {3}{G}: Until end of turn, this creature gets +1/+1 for each basic land type among lands you control. Activate only once each turn."),
    )
}
