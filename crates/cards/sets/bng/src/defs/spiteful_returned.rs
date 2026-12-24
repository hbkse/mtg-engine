use crate::helpers::*;
use crate::ids::SPITEFUL_RETURNED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Spiteful Returned: Bestow {3}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Whenever this creature or enchanted creature attacks, defending player loses 2 life.
// Enchanted creature gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITEFUL_RETURNED,
        "Spiteful Returned",
        "{1}{B}",
        &["Zombie"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .bestow("{3}{B}")
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::attacks(ObjectFilter::attached()),
            ]),
            vec![],
            // Rule 508.5: for an Aura, the player the enchanted
            // creature attacks.
            lose(2, PlayerRef::DefendingPlayer),
        )
        .with_text(
            "Whenever this creature or enchanted creature attacks, defending player loses 2 life.",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
