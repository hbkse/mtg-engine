use crate::helpers::*;
use crate::ids::HOWLSQUAD_HEAVY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Howlsquad Heavy: Start your engines!
// Other Goblins you control have haste.
// At the beginning of combat on your turn, create a 1/1 red Goblin creature token. That token attacks this combat if able.
// Max speed — {T}: Add {R} for each Goblin you control.
pub fn card() -> CardDefinition {
    let goblins = || ObjectFilter::permanent().subtype("Goblin").you_control();
    CardDefinition::creature(
        HOWLSQUAD_HEAVY,
        "Howlsquad Heavy",
        "{2}{R}",
        &["Goblin", "Mercenary"],
        2,
        3,
    )
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::grant(goblins().other(), Keyword::Haste))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("dft", token_ids::GOBLIN_1_1_RED), 1).named("created"),
                // "This combat" (rule 511.2: until end of combat).
                Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                    Objects::named("created"),
                    Restriction::AttacksEachCombatIfAble,
                ))),
            ]),
        )
        .with_text("At the beginning of combat on your turn, create a 1/1 red Goblin creature token. That token attacks this combat if able."),
    )
    .with_ability(Ability::max_speed(tap_mana_ability(Effect::produce(
        ManaProduce::Per {
            mana: Red,
            filter: goblins(),
        },
    ))))
}
