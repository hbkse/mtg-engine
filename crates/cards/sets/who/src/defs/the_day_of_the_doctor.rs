use crate::ids::THE_DAY_OF_THE_DOCTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, ExileUntil, LibraryPosition, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Day of the Doctor: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III — Exile cards from the top of your library until you exile a legendary card. You may play that card for as long as this Saga remains on the battlefield. Put the rest of those exiled cards on the bottom of your library in a random order.
// IV — Choose up to three Doctors. You may exile all other creatures. If you do, this Saga deals 13 damage to you.
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    CardDefinition::saga(THE_DAY_OF_THE_DOCTOR, "The Day of the Doctor", "{3}{R}{W}")
        .with_ability(
            Ability::chapter(
                &[1, 2, 3],
                vec![],
                Effect::seq(vec![
                    Effect::ExileFromTopUntil {
                        player: PlayerRef::Controller,
                        until: ExileUntil::Matching(
                            ObjectFilter::in_zone(FilterZone::Any).supertype(Supertype::Legendary),
                        ),
                        with_source: false,
                    }
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::Matching(exiled().supertype(Supertype::Legendary)),
                        choose: None,
                        until: PlayUntil::WhileSourceOnBattlefield,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(exiled().not_supertype(Supertype::Legendary)),
                        position: LibraryPosition::BottomInRandomOrder,
                    },
                ]),
            )
            .with_text("I, II, III — Exile cards from the top of your library until you exile a legendary card. You may play that card for as long as this Saga remains on the battlefield. Put the rest of those exiled cards on the bottom of your library in a random order."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent().subtype("Doctor"),
                        count: Amount::Fixed(3),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::exile(Objects::Matching(
                                ObjectFilter::creature().other_than(Objects::named("chosen")),
                            )),
                            Effect::damage(13, DamageTo::Players(PlayerRef::Controller)),
                        ])),
                    },
                ]),
            )
            .with_text("IV — Choose up to three Doctors. You may exile all other creatures. If you do, this Saga deals 13 damage to you."),
        )
}
