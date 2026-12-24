use crate::helpers::*;
use crate::ids::EOWYN_FEARLESS_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Éowyn, Fearless Knight: Haste
// When Éowyn enters, exile target creature an opponent controls with greater power. Legendary creatures you control gain protection from each of that creature's colors until end of turn.
pub fn card() -> CardDefinition {
    // Rule 608.2h: its colors as it last existed on the battlefield.
    let protection = Color::ALL.iter().map(|c| {
        Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().color(*c),
            },
            Effect::gain_ability(
                Objects::Matching(creatures_you_control().supertype(Supertype::Legendary)),
                protection_from(*c),
            ),
        )
    });
    CardDefinition::creature(
        EOWYN_FEARLESS_KNIGHT,
        "Éowyn, Fearless Knight",
        "{2}{R}{W}",
        &["Human", "Knight"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature().min_power_amount(
                Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    1,
                ),
            ))],
            Effect::seq(
                std::iter::once(Effect::exile(Objects::Target(0)))
                    .chain(protection)
                    .collect(),
            ),
        )
        .with_text("When Éowyn enters, exile target creature an opponent controls with greater power. Legendary creatures you control gain protection from each of that creature's colors until end of turn."),
    )
}
