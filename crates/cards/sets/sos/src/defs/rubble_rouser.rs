use crate::ids::RUBBLE_ROUSER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Rubble Rouser: When this creature enters, you may discard a card. If you do, draw a card.
// {T}, Exile a card from your graveyard: Add {R}. When you do, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    let damage_each_opponent = |n: i32| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Players(PlayerRef::EachOpponent),
        amount: Amount::Fixed(n),
    };
    CardDefinition::creature(
        RUBBLE_ROUSER,
        "Rubble Rouser",
        "{2}{R}",
        &["Dwarf", "Sorcerer"],
        1,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        })
        .with_text("When this creature enters, you may discard a card. If you do, draw a card."),
    )
    // Rule 605.1a: a mana ability (no target, adds mana); the
    // reflexive trigger (603.12) isn't, and uses the stack.
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![
                Cost::Tap,
                Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_control()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::add_mana(Red),
                Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(damage_each_opponent(1)),
                },
            ]),
        )
    }))
}
