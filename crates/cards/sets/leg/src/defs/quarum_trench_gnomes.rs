use crate::ids::QUARUM_TRENCH_GNOMES;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quarum Trench Gnomes: {T}: If target Plains is tapped for mana, it produces colorless mana instead of white mana.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUARUM_TRENCH_GNOMES,
        "Quarum Trench Gnomes",
        "{3}{R}",
        &["Gnome"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .subtype("Plains"),
            )],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::TheRestOfTheGame,
                effect: Box::new(Effect::rule_about(Objects::Target(0), |land| {
                    StaticAbility::Replace {
                        event: ProposedEvent::TappedForMana {
                            what: land,
                            at_least: 0,
                            colored_only: false,
                        },
                        instead: Instead::ProducesInsteadOf {
                            from: ManaType::White,
                            to: ManaType::Colorless,
                        },
                    }
                })),
            },
        )
        .with_text("{T}: If target Plains is tapped for mana, it produces colorless mana instead of white mana."),
    )
}
