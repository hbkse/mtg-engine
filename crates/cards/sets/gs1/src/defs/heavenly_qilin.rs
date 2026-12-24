use crate::ids::HEAVENLY_QILIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Heavenly Qilin: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever this creature attacks, another target creature you control gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEAVENLY_QILIN, "Heavenly Qilin", "{2}{W}", &["Kirin"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::creature().you_control().other()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            )
            .with_text("Whenever this creature attacks, another target creature you control gains flying until end of turn."),
        )
}
