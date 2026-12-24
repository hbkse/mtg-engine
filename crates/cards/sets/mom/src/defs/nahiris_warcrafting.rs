use crate::ids::NAHIRIS_WARCRAFTING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, DamageTo, Effect, Objects, PlayUntil, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nahiri's Warcrafting: Nahiri's Warcrafting deals 5 damage to target creature, planeswalker, or battle. Look at the top X cards of your library, where X is the excess damage dealt this way. You may exile one of those cards. Put the rest on the bottom of your library in a random order. You may play the exiled card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NAHIRIS_WARCRAFTING, "Nahiri's Warcrafting", "{1}{R}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Creature,
            CardType::Planeswalker,
            CardType::Battle,
        ]))],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(5),
            }
            .named("damaged"),
            // Rule 120.4a: the excess damage.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::excess_named("damaged")),
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }
            .named("taken"),
            Effect::MayPlay {
                what: Objects::named("taken"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: false,
                terms: Default::default(),
            },
        ]),
    )
}
