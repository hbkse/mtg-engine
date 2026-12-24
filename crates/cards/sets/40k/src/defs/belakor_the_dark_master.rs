use crate::helpers::*;
use crate::ids::BELAKOR_THE_DARK_MASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Be'lakor, the Dark Master: Flying
// Prince of Chaos — When Be'lakor enters, you draw X cards and you lose X life, where X is the number of Demons you control.
// Lord of Torment — Whenever another Demon you control enters, it deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    // Every Demon you control, not only creatures, this one included.
    let demons = || ObjectFilter::permanent().subtype("Demon").you_control();
    CardDefinition::creature(BELAKOR_THE_DARK_MASTER, "Be'lakor, the Dark Master", "{3}{U}{B}{R}", &["Demon", "Noble"], 6, 5)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Rule 107.3i: one X, counted once as the ability resolves.
            Ability::when_enters(Effect::seq(vec![
                Effect::call_amount("x", count(demons())),
                Effect::DrawCards { player: PlayerRef::Controller, count: Amount::named("x") },
                Effect::LoseLife { player: PlayerRef::Controller, amount: Amount::named("x") },
            ]))
            .with_text("Prince of Chaos — When Be'lakor enters, you draw X cards and you lose X life, where X is the number of Demons you control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(demons().other()),
                vec![TargetSpec::any_target()],
                // The Demon that entered is the source of the damage.
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity { of: Objects::Triggering, what: Quantity::Power },
                },
            )
            .with_text("Lord of Torment — Whenever another Demon you control enters, it deals damage equal to its power to any target."),
        )
}
