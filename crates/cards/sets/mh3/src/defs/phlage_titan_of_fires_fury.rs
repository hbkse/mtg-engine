use crate::ids::PHLAGE_TITAN_OF_FIRES_FURY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Phlage, Titan of Fire's Fury: When Phlage enters, sacrifice it unless it escaped.
// Whenever Phlage enters or attacks, it deals 3 damage to any target and you gain 3 life.
// Escape—{R}{R}{W}{W}, Exile five other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHLAGE_TITAN_OF_FIRES_FURY, "Phlage, Titan of Fire's Fury", "{1}{R}{W}", &["Elder", "Giant"], 6, 6)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::when(
                Condition::Not(Box::new(Condition::escaped())),
                Effect::sacrifice(Objects::This),
            ))
            .with_text("When Phlage enters, sacrifice it unless it escaped."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(3),
                    },
                    Effect::gain_life(3),
                ]),
            )
            .with_text("Whenever Phlage enters or attacks, it deals 3 damage to any target and you gain 3 life."),
        )
        .with_ability(Ability::escape("{R}{R}{W}{W}", 5))
}
