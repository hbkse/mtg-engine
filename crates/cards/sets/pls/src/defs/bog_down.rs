use crate::helpers::*;
use crate::ids::BOG_DOWN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bog Down: Kicker—Sacrifice two lands. (You may sacrifice two lands in addition to any other costs as you cast this spell.)
// Target player discards two cards. If this spell was kicked, that player discards three cards instead.
pub fn card() -> CardDefinition {
    // Rule 118.3: two costs, two different lands.
    let land = || {
        Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::sorcery(BOG_DOWN, "Bog Down", "{2}{B}")
        .with_ability(Ability::kicker_with(vec![land(), land()]))
        .spell(
            vec![TargetSpec::player()],
            Effect::if_else(
                Condition::Kicked,
                discard_for(3, PlayerRef::Target(0)),
                discard_for(2, PlayerRef::Target(0)),
            ),
        )
}
