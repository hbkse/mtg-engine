use crate::helpers::*;
use crate::ids::HELM_OF_OBEDIENCE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Helm of Obedience: {X}, {T}: Target opponent mills a card, then repeats this process until a creature card or X cards have been put into their graveyard this way, whichever comes first. If one or more creature cards were put into that graveyard this way, sacrifice this artifact and put one of them onto the battlefield under your control. X can't be 0.
pub fn card() -> CardDefinition {
    let milled = || ObjectFilter::card_in_graveyard().among(Objects::named("milled"));
    let size = |over: Objects| Amount::Aggregate {
        over,
        what: Aggregate::Count,
    };
    CardDefinition::artifact(HELM_OF_OBEDIENCE,"Helm of Obedience","{4}")
.with_ability(
// Rules 107.3a / 602.2b: "X can't be 0", checked with the X announced.
Ability::Activated(ActivatedAbility { condition: Some(Condition::AmountAtLeast { amount: Amount::X, n: 1 }), ..ActivatedAbility::new(vec![mana("{X}"), Cost::Tap], vec![TargetSpec::opponent()], Effect::seq(vec![
Effect::RepeatWhile { effect: Box::new(Effect::Mill { player: PlayerRef::Target(0), count: Amount::Fixed(1) }.joining("milled")), condition: Condition::All(vec![one_exists(ObjectFilter::card_in_library().owned_by(ControllerFilter::TargetPlayer(0))), Condition::Not(Box::new(one_exists(milled().with_type(CardType::Creature)))), Condition::Not(Box::new(Condition::AmountAtLeast { amount: Amount::Minus(Box::new(size(Objects::Matching(milled()))), Box::new(Amount::X)), n: 0 }))]) },
Effect::when(one_exists(milled().with_type(CardType::Creature)), Effect::seq(vec![Effect::sacrifice(Objects::This), Effect::choose_objects(PlayerRef::Controller, milled().with_type(CardType::Creature), 1).named("chosen"), Effect::PutOntoBattlefield { what: Objects::named("chosen"), owner_controls: false, tapped: false, counters: vec![], under: Some(PlayerRef::Controller), attached_to: None }]))])) }).with_text("{X}, {T}: Target opponent mills a card, then repeats this process until a creature card or X cards have been put into their graveyard this way, whichever comes first. If one or more creature cards were put into that graveyard this way, sacrifice this artifact and put one of them onto the battlefield under your control. X can't be 0."))
}
