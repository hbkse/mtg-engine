use crate::ids::HALFDANE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Halfdane: At the beginning of your upkeep, Halfdane's base power and toughness become equal to the power and toughness of target creature other than Halfdane until the end of your next upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HALFDANE,
        "Halfdane",
        "{1}{W}{U}{B}",
        &["Shapeshifter"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::creature().other()],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::UntilTheEndOfYourNextUpkeep,
                effect: Box::new(Effect::set_base_power_toughness(
                    Objects::This,
                    Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                    Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    },
                    true,
                )),
            },
        )
        .with_text("At the beginning of your upkeep, Halfdane's base power and toughness become equal to the power and toughness of target creature other than Halfdane until the end of your next upkeep."),
    )
}
