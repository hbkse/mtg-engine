use crate::ids::INVASION_OF_RAVNICA_GUILDPACT_PARAGON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Invasion of Ravnica: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, exile target nonland permanent an opponent controls that isn't exactly two colors.
// // Guildpact Paragon: Whenever you cast a spell that's exactly two colors, look at the top six cards of your library. You may reveal a card that's exactly two colors from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_RAVNICA_GUILDPACT_PARAGON,
        "Invasion of Ravnica",
        "{5}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .not_type(CardType::Land)
                    .opponent_controls()
                    .with(Predicate::Not(Box::new(Predicate::ColorCount {
                        min: Some(2),
                        max: Some(2),
                    }))),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When this Siege enters, exile target nonland permanent an opponent controls that isn't exactly two colors."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_RAVNICA_GUILDPACT_PARAGON,
            "Guildpact Paragon",
            "",
            &["Construct"],
            5,
            5,
        )
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().exactly_two_colors()),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library().exactly_two_colors(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("Whenever you cast a spell that's exactly two colors, look at the top six cards of your library. You may reveal a card that's exactly two colors from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        ),
    )
}
