use crate::ids::CLOAK_OF_CONFUSION;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cloak of Confusion: Enchant creature you control
// Whenever enchanted creature attacks and isn't blocked, you may have it assign no combat damage this turn. If you do, defending player discards a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CLOAK_OF_CONFUSION,
        "Cloak of Confusion",
        "{1}{B}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::restrict(Objects::Triggering, Restriction::AssignsNoCombatDamage),
                    Effect::DiscardAtRandom {
                        player: PlayerRef::DefendingPlayer,
                        count: Amount::Fixed(1),
                    },
                ])),
            },
        )
        .with_text("Whenever enchanted creature attacks and isn't blocked, you may have it assign no combat damage this turn. If you do, defending player discards a card at random."),
    )
}
