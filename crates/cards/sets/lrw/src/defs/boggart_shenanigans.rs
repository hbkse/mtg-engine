use crate::ids::BOGGART_SHENANIGANS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boggart Shenanigans: Whenever another Goblin you control is put into a graveyard from the battlefield, you may have this enchantment deal 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BOGGART_SHENANIGANS, "Boggart Shenanigans", "{2}{R}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Goblin"])
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::permanent()
                        .subtype("Goblin")
                        .you_control()
                        .other(),
                    FilterZone::Battlefield,
                ),
                vec![TargetSpec::player_or_planeswalker()],
                Effect::Optional {
                    effect: Box::new(Effect::damage(1, 0)),
                },
            )
            .with_text("Whenever another Goblin you control is put into a graveyard from the battlefield, you may have this enchantment deal 1 damage to target player or planeswalker."),
        )
}
