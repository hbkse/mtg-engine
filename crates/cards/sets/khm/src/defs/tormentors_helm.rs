use crate::ids::TORMENTORS_HELM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tormentor's Helm: Equipped creature gets +1/+1.
// Whenever equipped creature becomes blocked, it deals 1 damage to defending player.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TORMENTORS_HELM, "Tormentor's Helm", "{R}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Players(PlayerRef::DefendingPlayer),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever equipped creature becomes blocked, it deals 1 damage to defending player."),
        )
}
