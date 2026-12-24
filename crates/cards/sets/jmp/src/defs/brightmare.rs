use crate::ids::BRIGHTMARE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Brightmare: When this creature enters, tap up to one target creature. You gain life equal to that creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRIGHTMARE, "Brightmare", "{2}{W}", &["Unicorn"], 2, 3).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ]),
        )
        .with_text("When this creature enters, tap up to one target creature. You gain life equal to that creature's power."),
    )
}
