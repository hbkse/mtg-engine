use crate::ids::SIMIAN_SLING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Simian Sling: Equipped creature gets +1/+1.
// Whenever this creature or equipped creature becomes blocked, it deals 1 damage to defending player.
// Reconfigure {2} ({2}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIMIAN_SLING,
        "Simian Sling",
        "{R}",
        &["Equipment", "Monkey"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        // "It" is the blocked creature: the equipped creature deals the
        // damage when it's the one blocked (Scryfall ruling).
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::permanent()
                    .any_of(vec![ObjectFilter::attached_self(), ObjectFilter::attached()]),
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
        .with_text("Whenever this creature or equipped creature becomes blocked, it deals 1 damage to defending player."),
    )
    .with_reconfigure("{2}")
}
