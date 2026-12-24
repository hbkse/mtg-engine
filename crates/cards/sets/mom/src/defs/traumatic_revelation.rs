use crate::ids::TRAUMATIC_REVELATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Traumatic Revelation: Target opponent reveals their hand. You may choose a creature or battle card from it. If you do, that player discards that card. If you don't, incubate 3. (Create an Incubator token with three +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAUMATIC_REVELATION, "Traumatic Revelation", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            // Rule 701.20a: their hand is revealed as you choose from it;
            // rule 701.9a: a card from a hand into a graveyard is discarded.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand()
                    .any_type(&[CardType::Creature, CardType::Battle]),
                min: 0,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::named("taken"),
                    n: 0,
                },
                Effect::incubate(Amount::Fixed(3)),
            ),
        ]),
    )
}
