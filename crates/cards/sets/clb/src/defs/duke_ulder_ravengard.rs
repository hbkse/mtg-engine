use crate::helpers::*;
use crate::ids::DUKE_ULDER_RAVENGARD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Duke Ulder Ravengard: At the beginning of combat on your turn, another target creature you control gains haste and myriad until end of turn. (Whenever it attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUKE_ULDER_RAVENGARD, "Duke Ulder Ravengard", "{4}{R}{W}", &["Human", "Noble", "Soldier"], 5, 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                    Effect::gain_ability(Objects::Target(0), Ability::myriad()),
                ]),
            )
            .with_text("At the beginning of combat on your turn, another target creature you control gains haste and myriad until end of turn."),
        )
}
