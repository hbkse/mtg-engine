use crate::helpers::*;
use crate::ids::STINGING_STUDY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stinging Study: You draw X cards and you lose X life, where X is the mana value of a commander you own on the battlefield or in the command zone.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::named("chosen"),
        what: Quantity::ManaValue,
    };
    CardDefinition::instant(STINGING_STUDY, "Stinging Study", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            // With several, you choose one as this resolves (the ruling).
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::commander_in_play_or_command_zone(ControllerFilter::You),
                1,
            )
            .named("chosen"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: x(),
            },
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: x(),
            },
        ]),
    )
}
