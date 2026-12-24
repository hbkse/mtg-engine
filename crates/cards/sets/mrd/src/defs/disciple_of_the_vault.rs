use crate::helpers::*;
use crate::ids::DISCIPLE_OF_THE_VAULT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Disciple of the Vault: Whenever an artifact is put into a graveyard from the battlefield, you may have target opponent lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DISCIPLE_OF_THE_VAULT, "Disciple of the Vault", "{B}", &["Human", "Cleric"], 1, 1)
.with_ability(Ability::triggered(Trigger::put_into_graveyard_from(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact), FilterZone::Battlefield), vec![TargetSpec::opponent()], Effect::Optional { effect: Box::new(lose(1, PlayerRef::Target(0))) }).with_text("Whenever an artifact is put into a graveyard from the battlefield, you may have target opponent lose 1 life."))
}
