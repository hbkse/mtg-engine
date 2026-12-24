use crate::ids::WALL_OF_DUST;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Wall of Dust: Defender (This creature can't attack.)
// Whenever this creature blocks a creature, that creature can't attack during its controller's next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_DUST, "Wall of Dust", "{2}{R}", &["Wall"], 1, 4)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                // Rule 509.3b.
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: None,
                },
                vec![],
                // Rule 611.2a: only during that player's next turn.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::DuringNextTurn(PlayerRef::ControllerOf(
                        That::Triggering,
                    )),
                    effect: Box::new(Effect::restrict(
                        Objects::Triggering,
                        Restriction::CantAttack,
                    )),
                },
            )
            .with_text("Whenever this creature blocks a creature, that creature can't attack during its controller's next turn."),
        )
}
