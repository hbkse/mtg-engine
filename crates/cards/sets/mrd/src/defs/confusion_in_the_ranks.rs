use crate::ids::CONFUSION_IN_THE_RANKS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::SharedQuality;
use mtg_engine_core::target::TargetSpec;

// Confusion in the Ranks: Whenever an artifact, creature, or enchantment enters, its controller chooses target permanent another player controls that shares a card type with it. Exchange control of those permanents.
pub fn card() -> CardDefinition {
    let kinds = || {
        ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Enchantment,
        ])
    };
    CardDefinition::enchantment(CONFUSION_IN_THE_RANKS, "Confusion in the Ranks", "{3}{R}{R}")
.with_ability(Ability::triggered(Trigger::enters(kinds()), vec![TargetSpec::object(ObjectFilter::permanent().with(Predicate::Not(Box::new(Predicate::Controller(ControllerFilter::ControllerOf(That::Triggering))))).shares(SharedQuality::CardType, ObjectFilter::permanent().among(Objects::Triggering)))], Effect::ExchangeControl { a: Objects::Triggering, b: Objects::Target(0) }).targets_chosen_by(PlayerRef::ControllerOf(That::Triggering)).with_text("Whenever an artifact, creature, or enchantment enters, its controller chooses target permanent another player controls that shares a card type with it. Exchange control of those permanents."))
}
