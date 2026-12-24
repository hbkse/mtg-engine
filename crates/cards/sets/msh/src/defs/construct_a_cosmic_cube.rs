use crate::helpers::*;
use crate::ids::CONSTRUCT_A_COSMIC_CUBE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Construct a Cosmic Cube: Whenever you draw your second card each turn, create a 2/1 black Villain creature token with menace and put a plan counter on this enchantment.
// When the seventh plan counter is put on this enchantment, sacrifice it. When you do, you control target opponent during their next turn. (You see all cards that player could see and make all decisions for them.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONSTRUCT_A_COSMIC_CUBE, "Construct a Cosmic Cube", "{2}{B}")
        .with_subtypes(&["Plan"])
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, Some(2)),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("msh", token_ids::VILLAIN), 1),
                    put_counters(Objects::This, named("plan"), 1),
                ]),
            )
            .with_text("Whenever you draw your second card each turn, create a 2/1 black Villain creature token with menace and put a plan counter on this enchantment."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::nth_counter_put(ObjectFilter::attached_self(), named("plan"), 7),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::when(
                        Condition::YouSacrificedThisWay,
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::opponent()],
                            effect: Box::new(Effect::control_player(
                                0,
                                ForAsLongAs::DuringNextTurn(PlayerRef::Target(0)),
                            )),
                        },
                    ),
                ]),
            )
            .with_text("When the seventh plan counter is put on this enchantment, sacrifice it. When you do, you control target opponent during their next turn."),
        )
}
