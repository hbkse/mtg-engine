use crate::ids::HAMMER_OF_RUIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hammer of Ruin: Equipped creature gets +2/+0.
// Whenever equipped creature deals combat damage to a player, you may destroy target Equipment that player controls.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HAMMER_OF_RUIN, "Hammer of Ruin", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .subtype("Equipment")
                        .opponent_controls(),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                },
            )
            .with_text("Whenever equipped creature deals combat damage to a player, you may destroy target Equipment that player controls."),
        )
}
