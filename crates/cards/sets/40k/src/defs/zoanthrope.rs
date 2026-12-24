use crate::ids::ZOANTHROPE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Zoanthrope: Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)
// Flying, ward {2}
// Warp Blast — When this creature enters, it deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZOANTHROPE, "Zoanthrope", "{X}{U}{R}", &["Tyranid"], 0, 0)
        .ravenous()
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
            )
            .with_text("Warp Blast — When this creature enters, it deals X damage to any target."),
        )
}
