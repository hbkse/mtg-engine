use crate::helpers::*;
use crate::ids::LEGION_WARBOSS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Legion Warboss: Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// At the beginning of combat on your turn, create a 1/1 red Goblin creature token. That token gains haste until end of turn and attacks this combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEGION_WARBOSS,
        "Legion Warboss",
        "{2}{R}",
        &["Goblin", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::mentor())
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("grn", token_ids::GOBLIN_1_1_RED), 1).named("created"),
                Effect::gain_keyword(Objects::named("created"), Haste),
                // "This combat" (rule 511.2: until end of combat).
                Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                    Objects::named("created"),
                    Restriction::AttacksEachCombatIfAble,
                ))),
            ]),
        )
        .with_text("At the beginning of combat on your turn, create a 1/1 red Goblin creature token. That token gains haste until end of turn and attacks this combat if able."),
    )
}
