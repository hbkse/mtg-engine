use crate::helpers::*;
use crate::ids::BOROS_FURY_SHIELD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boros Fury-Shield: Prevent all combat damage that would be dealt by target attacking or blocking creature this turn. If {R} was spent to cast this spell, Boros Fury-Shield deals damage to that creature's controller equal to the creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOROS_FURY_SHIELD, "Boros Fury-Shield", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
            ObjectFilter::creature().attacking(),
            ObjectFilter::creature().is_blocking(),
        ]))],
        Effect::seq(vec![
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
            // The spell deals it, not the creature.
            Effect::when(
                spent(ManaType::Red),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ),
        ]),
    )
}
