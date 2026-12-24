use crate::ids::MARSH_CASUALTIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Marsh Casualties: Kicker {3} (You may pay an additional {3} as you cast this spell.)
// Creatures target player controls get -1/-1 until end of turn. If this spell was kicked, those creatures get -2/-2 until end of turn instead.
pub fn card() -> CardDefinition {
    let theirs = || Objects::Matching(ObjectFilter::creature().controlled_by_target(0));
    let shrink = |n: i32| Effect::Pump {
        what: theirs(),
        power: mtg_engine_core::effect::Amount::Fixed(-n),
        toughness: mtg_engine_core::effect::Amount::Fixed(-n),
    };
    CardDefinition::sorcery(MARSH_CASUALTIES, "Marsh Casualties", "{B}{B}")
        .with_ability(Ability::kicker("{3}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::if_else(Condition::Kicked, shrink(2), shrink(1)),
        )
}
