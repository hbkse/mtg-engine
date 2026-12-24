use crate::ids::SHARD_OF_BROKEN_GLASS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Shard of Broken Glass: Equipped creature gets +1/+0.
// Whenever equipped creature attacks, you may mill two cards.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SHARD_OF_BROKEN_GLASS, "Shard of Broken Glass", "{1}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    }),
                },
            )
            .with_text("Whenever equipped creature attacks, you may mill two cards."),
        )
}
