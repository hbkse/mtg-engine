use crate::ids::MISTER_NEGATIVE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mister Negative: Vigilance, lifelink
// Darkforce Inversion — When Mister Negative enters, you may exchange life totals with target opponent. If you lost life this way, draw that many cards.
// (Darkforce Inversion is an ability word, rule 207.2c.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTER_NEGATIVE,
        "Mister Negative",
        "{5}{W}{B}",
        &["Human", "Villain"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Vigilance, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // Your life total before the exchange; the life actually
                    // lost is measured against it (it may not happen, or be
                    // modified).
                    Effect::SetX(Amount::LifeOf(PlayerRef::Controller)),
                    Effect::ExchangeLifeTotals {
                        a: PlayerRef::Controller,
                        b: PlayerRef::Target(0),
                    },
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Minus(
                        Box::new(Amount::X),
                        Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    ),
                            n: 1,
                        },
                        Effect::DrawCards {
                            player: PlayerRef::Controller,
                            count: Amount::Minus(
                        Box::new(Amount::X),
                        Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    ),
                        },
                    ),
                ])),
            },
        )
        .with_text("Darkforce Inversion — When Mister Negative enters, you may exchange life totals with target opponent. If you lost life this way, draw that many cards."),
    )
}
