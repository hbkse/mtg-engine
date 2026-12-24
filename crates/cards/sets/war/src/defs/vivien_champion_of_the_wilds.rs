use crate::ids::VIVIEN_CHAMPION_OF_THE_WILDS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayUntil, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Vivien, Champion of the Wilds: You may cast creature spells as though they had flash.
// +1: Until your next turn, up to one target creature gains reach and vigilance.
// −2: Look at the top three cards of your library. Exile one face down and put the rest on the bottom of your library in any order. For as long as it remains exiled, you may cast it if it's a creature spell.
fn exile_top_face_down() -> Effect {
    Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(1),
        filter: ObjectFilter::in_zone(FilterZone::Library),
        min: 1,
        max: 1,
        destination: CardDestination::ExileFaceDown,
        rest: RestDestination::Stay,
        together: vec![],
    }
}

pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VIVIEN_CHAMPION_OF_THE_WILDS,
        "Vivien, Champion of the Wilds",
        "{2}{G}",
        "Vivien",
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
    }))
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
                Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
            ]))),
        )
        .with_text("+1: Until your next turn, up to one target creature gains reach and vigilance."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            // The chosen card stays in the library until it is known whether it is
            // a creature card (a face-down exiled card shows no types).
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(3),
                    filter: ObjectFilter::in_zone(FilterZone::Library),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                }.named("taken"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("taken"),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    },
                    Effect::seq(vec![
                        exile_top_face_down().named("exiled"),
                        Effect::MayPlay {
                            what: Objects::named("exiled"),
                            choose: None,
                            until: PlayUntil::WhileExiled,
                            free: false,
                            cast_only: true,
                            terms: Default::default(),
                        },
                    ]),
                    exile_top_face_down(),
                ),
            ]),
        )
        .with_text("−2: Look at the top three cards of your library. Exile one face down and put the rest on the bottom of your library in any order. For as long as it remains exiled, you may cast it if it's a creature spell."),
    )
}
