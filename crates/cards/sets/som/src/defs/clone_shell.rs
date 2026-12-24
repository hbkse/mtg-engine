use crate::ids::CLONE_SHELL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Clone Shell: Imprint — When this creature enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom of your library in any order.
// When this creature dies, turn the exiled card face up. If it's a creature card, put it onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLONE_SHELL, "Clone Shell", "{5}", &["Shapeshifter"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                // Rule 401.4: the rest go to the bottom in the order the
                // player chooses; the chosen card waits on top a moment.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryOf {
                        of: PlayerRef::Controller,
                        count: 4,
                    },
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                }.named("taken"),
                // Rules 406.3 / 607.2a: exiled face down, linked to the
                // dies ability; its looker may keep looking at it.
                Effect::ExileFaceDownWithSource(Objects::named("taken")),
            ]))
            .with_text("Imprint — When this creature enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom of your library in any order."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::seq(vec![
                    // Rule 406.3: turned face up in exile, it has its
                    // characteristics again.
                    Effect::TurnFaceUp(Objects::ExiledWithThis).named("turned"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("turned"),
                            filter: ObjectFilter::in_zone(FilterZone::Exile)
                                .with_type(CardType::Creature),
                        },
                        Effect::put_onto_battlefield(Objects::named("turned")),
                    ),
                ]),
            )
            .with_text("When this creature dies, turn the exiled card face up. If it's a creature card, put it onto the battlefield under your control."),
        )
}
