use crate::helpers::*;
use crate::ids::TYRANTS_FAMILIAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tyrant's Familiar: Flying, haste
// Lieutenant — As long as you control your commander, this creature gets +2/+2 and has "Whenever this creature attacks, it deals 7 damage to target creature defending player controls."
pub fn card() -> CardDefinition {
    CardDefinition::creature(TYRANTS_FAMILIAR, "Tyrant's Familiar", "{5}{R}{R}", &["Dragon"], 5, 5)
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(lieutenant(Ability::anthem(ObjectFilter::attached_self(), 2, 2)))
    .with_ability(lieutenant(have(
        ObjectFilter::attached_self(),
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::damage(7, 0),
        )
        .with_text("Whenever this creature attacks, it deals 7 damage to target creature defending player controls."),
    )))
}
