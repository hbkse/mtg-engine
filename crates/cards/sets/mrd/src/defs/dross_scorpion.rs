use crate::helpers::*;
use crate::ids::DROSS_SCORPION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Dross Scorpion: Whenever this creature or another artifact creature dies, you may untap target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DROSS_SCORPION, "Dross Scorpion", "{4}", &["Scorpion"], 3, 1)
.also_type(CardType::Artifact)
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::permanent().any_of(vec![ObjectFilter::attached_self(), ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact]))])), vec![TargetSpec::object(artifact())], Effect::Optional { effect: Box::new(Effect::Untap(Objects::Target(0))) }).with_text("Whenever this creature or another artifact creature dies, you may untap target artifact."))
}
