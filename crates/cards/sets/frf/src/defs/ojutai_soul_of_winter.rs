use crate::helpers::*;
use crate::ids::OJUTAI_SOUL_OF_WINTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ojutai, Soul of Winter: Flying, vigilance
// Whenever a Dragon you control attacks, tap target nonland permanent an opponent controls. That permanent doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OJUTAI_SOUL_OF_WINTER, "Ojutai, Soul of Winter", "{5}{W}{U}", &["Dragon"], 5, 6)
    .legendary().with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().subtype("Dragon")),
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            ]),
        )
        .with_text("Whenever a Dragon you control attacks, tap target nonland permanent an opponent controls. That permanent doesn't untap during its controller's next untap step."),
    )
}
