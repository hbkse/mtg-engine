use crate::helpers::*;
use crate::ids::GOBLIN_SAPPERS;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Goblin Sappers: {R}{R}, {T}: Target creature you control can't be blocked this turn. Destroy it and this creature at end of combat.
// {R}{R}{R}{R}, {T}: Target creature you control can't be blocked this turn. Destroy it at end of combat.
pub fn card() -> CardDefinition {
    let unblockable = |later: Effect| {
        Effect::seq(vec![
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            Effect::delayed(DelayedAt::EndOfCombat, later),
        ])
    };
    CardDefinition::creature(GOBLIN_SAPPERS,"Goblin Sappers","{1}{R}",&["Goblin"],1,1)
.with_ability(Ability::activated(vec![mana("{R}{R}"), Cost::Tap], vec![TargetSpec::creature().you_control()], unblockable(Effect::Destroy(Objects::Matching(ObjectFilter::permanent().any_of(vec![ObjectFilter::attached_self(), ObjectFilter::permanent().with(Predicate::IsTarget(0))]))))).with_text("{R}{R}, {T}: Target creature you control can't be blocked this turn. Destroy it and this creature at end of combat."))
.with_ability(Ability::activated(vec![mana("{R}{R}{R}{R}"), Cost::Tap], vec![TargetSpec::creature().you_control()], unblockable(Effect::Destroy(Objects::Target(0)))).with_text("{R}{R}{R}{R}, {T}: Target creature you control can't be blocked this turn. Destroy it at end of combat."))
}
