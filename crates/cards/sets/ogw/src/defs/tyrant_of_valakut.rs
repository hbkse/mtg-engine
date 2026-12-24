use crate::ids::TYRANT_OF_VALAKUT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tyrant of Valakut: Surge {3}{R}{R} (You may cast this spell for its surge cost if you or a teammate has cast another spell this turn.)
// Flying
// When this creature enters, if its surge cost was paid, it deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TYRANT_OF_VALAKUT, "Tyrant of Valakut", "{5}{R}{R}", &["Dragon"], 5, 4)
        .with_ability(Ability::surge("{3}{R}{R}"))
        .with_keywords(&[Keyword::Flying])
        // Rules 603.4 / 400.7d: read on the permanent the spell became.
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::surge_cost_paid(),
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(3),
                },
            )
            .with_text("When this creature enters, if its surge cost was paid, it deals 3 damage to any target."),
        )
}
