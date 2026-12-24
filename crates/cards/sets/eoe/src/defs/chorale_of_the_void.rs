use crate::helpers::*;
use crate::ids::CHORALE_OF_THE_VOID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Chorale of the Void: Enchant creature you control
// Whenever enchanted creature attacks, put target creature card from defending player's graveyard onto the battlefield under your control tapped and attacking.
// Void — At the beginning of your end step, sacrifice this Aura unless a nonland permanent left the battlefield this turn or a spell was warped this turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CHORALE_OF_THE_VOID,
        "Chorale of the Void",
        "{3}{B}",
        creatures_you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(Creature)
                    .controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                }.named("entered"),
                // Rule 508.4: it enters attacking, never "attacked".
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
            ]),
        )
        .with_text("Whenever enchanted creature attacks, put target creature card from defending player's graveyard onto the battlefield under your control tapped and attacking."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::when(
                Condition::Not(Box::new(Condition::void())),
                Effect::sacrifice(Objects::This),
            ),
        )
        .with_text("Void — At the beginning of your end step, sacrifice this Aura unless a nonland permanent left the battlefield this turn or a spell was warped this turn."),
    )
}
