use crate::ids::SCALPELEXIS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};

// Scalpelexis: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever this creature deals combat damage to a player, that player exiles the top four cards of their library. If two or more of those cards have the same name, repeat this process.
pub fn card() -> CardDefinition {
    let those = |what: Aggregate| Amount::Aggregate {
        over: Objects::named("exiled"),
        what,
    };
    CardDefinition::creature(SCALPELEXIS, "Scalpelexis", "{4}{U}", &["Beast"], 1, 5)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                // Rule 608.2c: the damaged player exiles, then the process
                // repeats while two of those cards share a name.
                Effect::RepeatWhile {
                    effect: Box::new(Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Triggering,
                        count: Box::new(Amount::Fixed(4)),
                    }).named("exiled")),
                    condition: Condition::Not(Box::new(Condition::AmountEquals {
                        amount: Amount::Minus(
                            Box::new(those(Aggregate::Count)),
                            Box::new(those(Aggregate::DistinctNames)),
                        ),
                        n: 0,
                    })),
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, that player exiles the top four cards of their library. If two or more of those cards have the same name, repeat this process."),
        )
}
