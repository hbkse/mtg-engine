use crate::ids::UNIFICATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Unification: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — The owner of up to one target creature draws two cards, then shuffles that creature into their library.
// II — You may put a Spacecraft card from your hand or graveyard onto the battlefield.
// III — You and target opponent each draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::saga(UNIFICATION, "Unification", "{3}{W}{U}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::creature().optional()],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::OwnerOfTarget(0),
                        count: Amount::Fixed(2),
                    },
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Shuffled,
                    },
                ]),
            )
            .with_text("I — The owner of up to one target creature draws two cards, then shuffles that creature into their library."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandAndGraveyard,
                    filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Spacecraft"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("II — You may put a Spacecraft card from your hand or graveyard onto the battlefield."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::draw(2),
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(2),
                    },
                ]),
            )
            .with_text("III — You and target opponent each draw two cards."),
        )
}
