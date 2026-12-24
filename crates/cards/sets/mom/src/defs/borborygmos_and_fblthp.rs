use crate::helpers::*;
use crate::ids::BORBORYGMOS_AND_FBLTHP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, DamageTo, Effect, LibraryPosition, Objects,
    PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Borborygmos and Fblthp: Whenever Borborygmos and Fblthp enters or attacks, draw a card, then you may discard any number of land cards. When you discard one or more cards this way, Borborygmos and Fblthp deals twice that much damage to target creature.
// {1}{U}: Put Borborygmos and Fblthp into its owner's library third from the top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BORBORYGMOS_AND_FBLTHP,
        "Borborygmos and Fblthp",
        "{2}{G}{U}{R}",
        &["Cyclops", "Homunculus"],
        6,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                // Rule 701.9a: cards chosen from the hand to the graveyard
                // are discarded.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().you_own().with_type(CardType::Land),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                // Rule 603.12: "When you discard one or more cards this way".
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("taken"),
                        n: 1,
                    },
                    Effect::seq(vec![
                        Effect::SetX(Amount::named("taken")),
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::creature()],
                            effect: Box::new(Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Target(0),
                                amount: Amount::Scaled(Box::new(Amount::X), 2),
                            }),
                        },
                    ]),
                ),
            ]),
        )
        .with_text("Whenever Borborygmos and Fblthp enters or attacks, draw a card, then you may discard any number of land cards. When you discard one or more cards this way, Borborygmos and Fblthp deals twice that much damage to target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::NthFromTop(3),
            },
        )
        .with_text("{1}{U}: Put Borborygmos and Fblthp into its owner's library third from the top."),
    )
}
