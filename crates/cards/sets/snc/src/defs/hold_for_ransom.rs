use crate::helpers::*;
use crate::ids::HOLD_FOR_RANSOM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hold for Ransom: Enchant creature
// Enchanted creature can't attack or block and has "{7}: Hold for Ransom's controller sacrifices it and draws a card. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HOLD_FOR_RANSOM,
        "Hold for Ransom",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    // Rule 201.5a: "Hold for Ransom" in the granted ability is the Aura
    // that granted it; the enchanted creature's controller activates it
    // (602.2), and the Aura's controller sacrifices it (701.21a) and draws.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated_sorcery(
                vec![mana("{7}")],
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice_by(Objects::Matching(
                        ObjectFilter::permanent().granting_source(),
                    ), PlayerRef::ControllerOfGranter),
                    Effect::DrawCards {
                        player: PlayerRef::ControllerOfGranter,
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("{7}: Hold for Ransom's controller sacrifices it and draws a card. Activate only as a sorcery."),
        ),
    }))
}
