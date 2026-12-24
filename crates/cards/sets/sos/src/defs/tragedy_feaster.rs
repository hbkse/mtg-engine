use crate::helpers::*;
use crate::ids::TRAGEDY_FEASTER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Tragedy Feaster: Trample
// Ward—Discard a card.
// Infusion — At the beginning of your end step, sacrifice a permanent unless you gained life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRAGEDY_FEASTER, "Tragedy Feaster", "{2}{B}{B}", &["Demon"], 7, 6)
        .with_keywords(&[Trample])
        .with_ability(Ability::ward_with(ResolutionCost::Discard { count: 1 }, "Discard a card."))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::when(
                    Condition::Not(Box::new(gained_life_this_turn())),
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::permanent(),
                        count: Amount::Fixed(1),
                    },
                ),
            )
            .with_text("Infusion — At the beginning of your end step, sacrifice a permanent unless you gained life this turn."),
        )
}
