use crate::helpers::*;
use crate::ids::CUT_YOUR_LOSSES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cut Your Losses: Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When you do, copy this spell and you may choose a new target for the copy.)
// Target player mills half their library, rounded down.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CUT_YOUR_LOSSES, "Cut Your Losses", "{4}{U}{U}")
        .with_ability(Ability::casualty(2))
        .spell(
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Half {
                    of: Box::new(count(
                        ObjectFilter::card_in_library().controlled_by_target(0),
                    )),
                    round_up: false,
                },
            },
        )
}
