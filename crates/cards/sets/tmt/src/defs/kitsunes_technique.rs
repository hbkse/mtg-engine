use crate::helpers::*;
use crate::ids::KITSUNES_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Kitsune's Technique: Sneak {1}{U} (You may cast this spell for {1}{U} if you also return an unblocked attacker you control to hand during the declare blockers step.)
// Target opponent mills half their library, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KITSUNES_TECHNIQUE, "Kitsune's Technique", "{4}{U}{U}")
        .with_ability(Ability::sneak("{1}{U}"))
        .spell(
            vec![TargetSpec::opponent()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Half {
                    of: Box::new(count(
                        ObjectFilter::card_in_library().owned_by(ControllerFilter::TargetPlayer(0)),
                    )),
                    round_up: true,
                },
            },
        )
}
