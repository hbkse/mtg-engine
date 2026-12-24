use crate::ids::LEYLINE_OF_COMBUSTION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Leyline of Combustion: If this card is in your opening hand, you may begin the game with it on the battlefield.
// Whenever you and/or at least one permanent you control becomes the target of a spell or ability an opponent controls, this enchantment deals 2 damage to that player.
pub fn card() -> CardDefinition {
    let targeted_by_opponent = || EventFilter::new(EventKind::Targeted).by(Who::Opponent);
    CardDefinition::enchantment(LEYLINE_OF_COMBUSTION, "Leyline of Combustion", "{2}{R}{R}")
        .with_ability(Ability::Static(StaticAbility::may_begin_game_on_battlefield()))
        .with_ability(
            // Rule 603.2c: once for the targets one spell or ability
            // chooses together, you and/or your permanents.
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::OneOrMore(
                        targeted_by_opponent().with(EventPredicate::TargetPlayer(Who::You)),
                    ),
                    Trigger::OneOrMore(
                        targeted_by_opponent().object(ObjectFilter::permanent().you_control()),
                    ),
                ]),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("Whenever you and/or at least one permanent you control becomes the target of a spell or ability an opponent controls, this enchantment deals 2 damage to that player."),
        )
}
