use crate::ids::INTO_THE_FIRE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, DamageTo, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Into the Fire: Choose one —
// • Into the Fire deals 2 damage to each creature, planeswalker, and battle.
// • Put any number of cards from your hand on the bottom of your library, then draw that many cards plus one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INTO_THE_FIRE, "Into the Fire", "{2}{R}").modal(vec![
        (
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::permanent().any_type(&[
                    CardType::Creature,
                    CardType::Planeswalker,
                    CardType::Battle,
                ])),
                amount: Amount::Fixed(2),
            },
        ),
        (
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().you_own(),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                Effect::PutIntoLibrary {
                    what: Objects::named("taken"),
                    position: LibraryPosition::BottomArrangedByOwner,
                }
                .named("put away"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Plus(Box::new(Amount::named("put away")), 1),
                },
            ]),
        ),
    ])
}
