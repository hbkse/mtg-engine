use crate::helpers::*;
use crate::ids::RAKDOS_PATRON_OF_CHAOS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Rakdos, Patron of Chaos: Flying, trample
// At the beginning of your end step, target opponent may sacrifice two nonland, nontoken permanents of their choice. If they don't, you draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_PATRON_OF_CHAOS,
        "Rakdos, Patron of Chaos",
        "{4}{B}{R}",
        &["Demon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::opponent()],
            Effect::PayOrElse {
                payer: PlayerRef::Target(0),
                cost: ResolutionCost::SacrificeSeveral {
                    filter: nonland_permanent().token(false),
                    count: 2,
                },
                then: None,
                otherwise: Some(Box::new(Effect::draw(2))),
            },
        )
        .with_text("At the beginning of your end step, target opponent may sacrifice two nonland, nontoken permanents of their choice. If they don't, you draw two cards."),
    )
}
