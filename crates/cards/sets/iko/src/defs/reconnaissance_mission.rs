use crate::helpers::*;
use crate::ids::RECONNAISSANCE_MISSION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Reconnaissance Mission: Whenever a creature you control deals combat damage to a player, you may draw a card.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        RECONNAISSANCE_MISSION,
        "Reconnaissance Mission",
        "{2}{U}{U}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text(
            "Whenever a creature you control deals combat damage to a player, you may draw a card.",
        ),
    )
    .with_ability(Ability::cycling("{2}"))
}
