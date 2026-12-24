use crate::helpers::*;
use crate::ids::FLOURISHING_BLOOM_KIN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Flourishing Bloom-Kin: This creature gets +1/+1 for each Forest you control.
// Disguise {4}{G}
// When this creature is turned face up, search your library for up to two Forest cards and reveal them. Put one of them onto the battlefield tapped and the other into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let forests = || count(ObjectFilter::permanent().subtype("Forest").you_control());
    // As Cultivate: the cards found stay (revealed) in the library; one is
    // chosen for the battlefield, the other goes to the hand.
    let found = ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::creature(
        FLOURISHING_BLOOM_KIN,
        "Flourishing Bloom-Kin",
        "{1}{G}",
        &["Plant", "Elemental"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: forests(),
        toughness: forests(),
    }))
    .with_ability(Ability::disguise("{4}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Forest"),
                    2,
                    CardDestination::Stay,
                ).named("found"),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: found.clone(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }.named("chosen"),
                Effect::ReturnToHand(Objects::Matching(found.other_than(Objects::named("chosen")))),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
        .with_text("When this creature is turned face up, search your library for up to two Forest cards and reveal them. Put one of them onto the battlefield tapped and the other into your hand, then shuffle."),
    )
}
