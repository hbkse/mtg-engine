use crate::helpers::*;
use crate::ids::BECOME_ANONYMOUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Become Anonymous: Exile target nontoken creature you own and the top two cards of your library in a face-down pile, shuffle that pile, then cloak those cards. They enter tapped. (To cloak a card, put it onto the battlefield face down as a 2/2 creature with ward {2}. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    let pile = || {
        Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::card_in_exile().among(Objects::named("exiled")),
            ObjectFilter::card_in_exile().among(Objects::named("exiled next")),
        ]))
    };
    CardDefinition::instant(BECOME_ANONYMOUS, "Become Anonymous", "{2}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().token(false).you_own(),
        )],
        Effect::seq(vec![
            // Rule 406.3: a face-down pile of it and the top two cards.
            Effect::ExileFaceDown(Objects::Target(0)).named("exiled"),
            Effect::ExileFaceDown(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(2)),
            })
            .named("exiled next"),
            Effect::ShufflePile(pile()).named("put away"),
            Effect::cloak(Objects::named("put away")).tapped(),
        ]),
    )
}
