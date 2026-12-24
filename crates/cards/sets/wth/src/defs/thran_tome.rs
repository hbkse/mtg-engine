use crate::helpers::*;
use crate::ids::THRAN_TOME;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thran Tome: {5}, {T}: Reveal the top three cards of your library. Target opponent chooses one of those cards. Put that card into your graveyard, then draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THRAN_TOME, "Thran Tome", "{4}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::Reveal(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(3)),
                    }),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Target(0),
                        from: CardSource::TopOfLibraryOf {
                            of: PlayerRef::Controller,
                            count: 3,
                        },
                        filter: ObjectFilter::card_in_library(),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Graveyard,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                    Effect::draw(2),
                ]),
            )
            .with_text("{5}, {T}: Reveal the top three cards of your library. Target opponent chooses one of those cards. Put that card into your graveyard, then draw two cards."),
        )
}
