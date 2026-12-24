use crate::helpers::*;
use crate::ids::ELDER_MASTERY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Elder Mastery: Enchant creature
// Enchanted creature gets +3/+3 and has flying.
// Whenever enchanted creature deals damage to a player, that player discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ELDER_MASTERY,
        "Elder Mastery",
        "{3}{U}{B}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                None,
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            discard_for(2, PlayerRef::Triggering),
        )
        .with_text(
            "Whenever enchanted creature deals damage to a player, that player discards two cards.",
        ),
    )
}
