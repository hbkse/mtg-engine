use crate::ids::CELESTIAL_MANTLE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Celestial Mantle: Enchant creature
// Enchanted creature gets +3/+3.
// Whenever enchanted creature deals combat damage to a player, double its controller's life total.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CELESTIAL_MANTLE,
        "Celestial Mantle",
        "{3}{W}{W}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            // Rule 119.5: the life total becomes twice what it is, the
            // player gaining or losing the difference (a negative total
            // doubles to twice as negative; ruling). "Its controller": the
            // creature that dealt the damage, whoever controls it as this
            // resolves, or as it last existed (ruling), not whatever the
            // Aura enchants then.
            Effect::SetLifeTotal {
                player: PlayerRef::ControllerOf(That::Triggering),
                amount: Amount::Scaled(
                    Box::new(Amount::LifeOf(PlayerRef::ControllerOf(That::Triggering))),
                    2,
                ),
            },
        )
        .with_text("Whenever enchanted creature deals combat damage to a player, double its controller's life total."),
    )
}
