use crate::helpers::*;
use crate::ids::OLD_HOB_ALLEYCAT_BLUES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Old Hob, Alleycat Blues: At the beginning of combat on your turn, create a 2/2 red Mutant creature token. It gains haste until end of turn. Destroy it at the beginning of the next end step.
// {1}{W}: Target attacking creature token gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLD_HOB_ALLEYCAT_BLUES,
        "Old Hob, Alleycat Blues",
        "{4}{R}",
        &["Cat", "Mutant", "Rebel"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("tmt", token_ids::MUTANT_2_2_RED), 1).named("created"),
                // Rule 603.7c: the delayed trigger refers to the token just
                // created.
                at_next_end_step(Effect::Destroy(Objects::named("created"))),
                Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
            ]),
        )
        .with_text("At the beginning of combat on your turn, create a 2/2 red Mutant creature token. It gains haste until end of turn. Destroy it at the beginning of the next end step."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().token(true),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_text("{1}{W}: Target attacking creature token gains indestructible until end of turn."),
    )
}
