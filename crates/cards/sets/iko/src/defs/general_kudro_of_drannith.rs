use crate::helpers::*;
use crate::ids::GENERAL_KUDRO_OF_DRANNITH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// General Kudro of Drannith: Other Humans you control get +1/+1.
// Whenever General Kudro or another Human you control enters, exile target card from an opponent's graveyard.
// {2}, Sacrifice two Humans: Destroy target creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GENERAL_KUDRO_OF_DRANNITH, "General Kudro of Drannith", "{1}{W}{B}", &["Human", "Soldier"], 3, 3)
    .legendary()
    .with_ability(Ability::anthem(ObjectFilter::permanent().you_control().subtype("Human").other(), 1, 1))
    .with_ability(Ability::triggered(
        Trigger::enters(ObjectFilter::permanent().any_of(vec![ObjectFilter::attached_self(), ObjectFilter::permanent().you_control().subtype("Human")])),
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent))],
        Effect::exile(Objects::Target(0)),
    )
    .with_text("Whenever General Kudro or another Human you control enters, exile target card from an opponent's graveyard."))
    .with_ability(Ability::activated(
        vec![mana("{2}"), Cost::SacrificeMatching(ObjectFilter::permanent().you_control().subtype("Human")), Cost::SacrificeMatching(ObjectFilter::permanent().you_control().subtype("Human"))],
        vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
        Effect::Destroy(Objects::Target(0)),
    )
    .with_text("{2}, Sacrifice two Humans: Destroy target creature with power 4 or greater."))
}
