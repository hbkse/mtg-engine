use crate::helpers::*;
use crate::ids::DISPERSING_ORB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dispersing Orb: {3}{U}, Sacrifice a permanent: Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DISPERSING_ORB, "Dispersing Orb", "{3}{U}{U}").with_ability(
        Ability::activated(
            vec![
                mana("{3}{U}"),
                Cost::SacrificeMatching(ObjectFilter::permanent()),
            ],
            vec![TargetSpec::permanent()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{3}{U}, Sacrifice a permanent: Return target permanent to its owner's hand."),
    )
}
