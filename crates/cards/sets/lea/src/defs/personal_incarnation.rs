use crate::helpers::*;
use crate::ids::PERSONAL_INCARNATION;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Personal Incarnation: {0}: The next 1 damage that would be dealt to this
// creature this turn is dealt to its owner instead. Only this creature's
// owner may activate this ability. When this creature dies, its owner loses
// half their life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERSONAL_INCARNATION,
        "Personal Incarnation",
        "{3}{W}{W}{W}",
        &["Avatar", "Incarnation"],
        6,
        6,
    )
    .with_ability(
        // Rule 602.1b: only its owner may activate it.
        Ability::Activated(ActivatedAbility {
            activator: Activator::Owner,
            ..ActivatedAbility::new(
                vec![mana("{0}")],
                vec![],
                // Rules 615.7 / 614.9: a one-damage redirection shield.
                DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                    .next(Amount::Fixed(1))
                    .redirect_to(DamageTo::Players(PlayerRef::OwnerOfThis))
                    .effect(),
            )
        })
        .with_text("{0}: The next 1 damage that would be dealt to this creature this turn is dealt to its owner instead. Only this creature's owner may activate this ability."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::OwnerOfThis,
                amount: Amount::Half {
                    of: Box::new(Amount::LifeOf(PlayerRef::OwnerOfThis)),
                    round_up: true,
                },
            },
        )
        .with_text("When this creature dies, its owner loses half their life, rounded up."),
    )
}
