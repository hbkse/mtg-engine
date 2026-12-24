use crate::ids::HAWKEYES_BOW;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hawkeye's Bow: Equipped creature gets +1/+0 and has reach.
// Whenever equipped creature becomes tapped, it deals 1 damage to each opponent.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HAWKEYES_BOW, "Hawkeye's Bow", "{R}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Reach))
        .with_ability(
            // It's the source.
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::attached()),
                vec![],
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text(
                "Whenever equipped creature becomes tapped, it deals 1 damage to each opponent.",
            ),
        )
}
