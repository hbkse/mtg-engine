use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

/// Wicked (rule 111.10q): a colorless Aura Role enchantment token with
/// enchant creature, "Enchanted creature gets +1/+1," and "When this token
/// is put into a graveyard from the battlefield, each opponent loses 1
/// life." (A token put into a graveyard is there until state-based actions
/// remove it, 111.7, so it triggers.)
pub fn token() -> CardDefinition {
    CardDefinition::role_token("Wicked")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text(
                "When this Aura is put into a graveyard from the battlefield, each opponent loses 1 life.",
            ),
        )
}
