use crate::ids::STOMPING_SLABS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stomping Slabs: Reveal the top seven cards of your library, then put those cards on the bottom of your library in any order. If a card named Stomping Slabs was revealed this way, Stomping Slabs deals 7 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STOMPING_SLABS, "Stomping Slabs", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            // Rule 701.20a.
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(7)),
            }),
            // How many of the revealed cards are Stomping Slabs: all of them
            // are "chosen" (nothing is moved), and the name says how many.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(7),
                filter: ObjectFilter::card_in_library().named("Stomping Slabs"),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::SetX(Amount::named("taken")),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(7),
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 0,
                destination: CardDestination::Stay,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 1,
                },
                Effect::damage(7, 0),
            ),
        ]),
    )
}
