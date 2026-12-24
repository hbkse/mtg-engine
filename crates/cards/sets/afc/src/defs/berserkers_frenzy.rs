use crate::ids::BERSERKERS_FRENZY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Berserker's Frenzy: Cast this spell only before combat or during combat before blockers are declared.
// Roll two d20 and ignore the lower roll.
// 1—14 | Choose any number of creatures. They block this turn if able.
// 15—20 | You choose which creatures block this turn and how those creatures block.
pub fn card() -> CardDefinition {
    let block_if_able = Effect::seq(vec![
        Effect::ChooseObjects {
            chooser: PlayerRef::Controller,
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(i32::MAX),
            add_to_chosen: false,
            per_type: false,
            up_to: true,
            together: vec![],
        }
        .named("creatures"),
        Effect::restrict(Objects::named("creatures"), Restriction::BlocksIfAble),
    ]);
    CardDefinition::instant(BERSERKERS_FRENZY, "Berserker's Frenzy", "{2}{R}")
        // Rules 506.8c-d: before the turn's first combat phase (its
        // beginning, still before attackers are declared, is during
        // combat), or in any of them before blockers.
        .with_ability(Ability::CastOnly(Condition::Any(vec![
            Condition::BeforeAttackersDeclared,
            Condition::DuringCombat {
                before_blockers: true,
            },
        ])))
        .spell(
            vec![],
            Effect::roll_dice(Amount::Fixed(2), 20)
                .die_result_at_most(14, block_if_able)
                .die_result_at_least(
                    15,
                    Effect::this_turn_only(StaticAbility::ChoosesOpponentsBlocks),
                )
                .ignoring_lowest_roll(),
        )
}
