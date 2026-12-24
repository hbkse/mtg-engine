use crate::helpers::*;
use crate::ids::SANWELL_AVENGER_ACE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Sanwell, Avenger Ace: As long as an artifact creature you control is attacking, prevent all damage that would be dealt to Sanwell.
// Whenever Sanwell becomes tapped, exile the top six cards of your library. You may cast a Vehicle or artifact creature spell from among them. Then put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let artifact_creature = |filter: ObjectFilter| {
        filter
            .with_type(CardType::Creature)
            .with(Predicate::Type(vec![CardType::Artifact]))
    };
    CardDefinition::creature(SANWELL_AVENGER_ACE, "Sanwell, Avenger Ace", "{1}{W}", &["Human", "Pilot"], 3, 1)
.legendary()
.with_ability(self_static(
    control_at_least(artifact_creature(ObjectFilter::permanent()).attacking(), 1),
    StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: None,
        to_player: None,
        amount: Default::default(),
    },
))
.with_ability(Ability::triggered(
    Trigger::becomes_tapped(ObjectFilter::attached_self()),
    vec![],
    Effect::seq(vec![
        Effect::exile(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(6)) }).named("exiled"),
        Effect::cast_any_number(Objects::named("exiled"), false)
            .cast_up_to(1)
            .casting_spells(ObjectFilter::spell().any_of(vec![
                ObjectFilter::spell().subtype("Vehicle"),
                artifact_creature(ObjectFilter::spell()),
            ])),
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::card_in_exile().among(Objects::named("exiled"))),
            position: LibraryPosition::BottomInRandomOrder,
        },
    ]),
).with_text("Whenever Sanwell becomes tapped, exile the top six cards of your library. You may cast a Vehicle or artifact creature spell from among them. Then put the rest on the bottom of your library in a random order."))
}
