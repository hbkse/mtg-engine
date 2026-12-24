use crate::helpers::*;
use crate::ids::BARBED_WIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Barbed Wire: At the beginning of each player's upkeep, this artifact deals 1 damage to that player.
// {2}: Prevent the next 1 damage that would be dealt by this artifact this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BARBED_WIRE, "Barbed Wire", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of each player's upkeep, this artifact deals 1 damage to that player."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                // Rule 615.7.
                DamageShield::dealt_by(Objects::This)
                    .next(Amount::Fixed(1))
                    .effect(),
            )
            .with_text("{2}: Prevent the next 1 damage that would be dealt by this artifact this turn."),
        )
}
