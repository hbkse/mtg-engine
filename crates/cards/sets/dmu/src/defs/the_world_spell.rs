use crate::helpers::*;
use crate::ids::THE_WORLD_SPELL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::FilterZone;

// The World Spell: Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw step. Skipped chapters don't trigger. Sacrifice after III.)
// I, II — Look at the top seven cards of your library. You may reveal a non-Saga permanent card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// III — Put up to two non-Saga permanent cards from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_WORLD_SPELL, "The World Spell", "{5}{G}{G}")
        .with_ability(Ability::read_ahead())
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(7),
                    filter: permanent_card(FilterZone::Library).not_subtype("Saga"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("I, II — Look at the top seven cards of your library. You may reveal a non-Saga permanent card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: permanent_card(FilterZone::Hand).not_subtype("Saga"),
                    min: 0,
                    max: 2,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("III — Put up to two non-Saga permanent cards from your hand onto the battlefield."),
        )
}
