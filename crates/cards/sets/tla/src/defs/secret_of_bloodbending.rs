use crate::ids::SECRET_OF_BLOODBENDING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Secret of Bloodbending: As an additional cost to cast this spell, you may waterbend {10}.
// You control target opponent during their next combat phase. If this spell's additional cost was paid, you control that player during their next turn instead. (You see all cards that player could see and make all decisions for them.)
// Exile Secret of Bloodbending.
pub fn card() -> CardDefinition {
    let them = PlayerRef::Target(0);
    CardDefinition::sorcery(
        SECRET_OF_BLOODBENDING,
        "Secret of Bloodbending",
        "{U}{U}{U}{U}",
    )
    .with_subtypes(&["Lesson"])
    .with_ability(Ability::OptionalAdditionalCost(Cost::waterbend("{10}")))
    .spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::if_else(
                Condition::AdditionalCostPaid,
                Effect::control_player(0, ForAsLongAs::DuringNextTurn(them)),
                Effect::control_player(0, ForAsLongAs::DuringNextCombatPhase(them)),
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
