use crate::helpers::*;
use crate::ids::ALERT_HEEDBONDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Alert Heedbonder: Vigilance
// At the beginning of your end step, you gain 1 life for each creature you control with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALERT_HEEDBONDER, "Alert Heedbonder", "{1}{G/W}{G/W}", &["Human", "Scout"], 2, 4)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::triggered(
        Trigger::your_end_step(),
        vec![],
        Effect::GainLife { player: PlayerRef::Controller, amount: count(creatures_you_control().with_keyword(Keyword::Vigilance)) },
    )
    .with_text("At the beginning of your end step, you gain 1 life for each creature you control with vigilance."))
}
