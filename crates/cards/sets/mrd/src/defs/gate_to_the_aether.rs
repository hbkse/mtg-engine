use crate::ids::GATE_TO_THE_AETHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Gate to the Aether: At the beginning of each player's upkeep, that player reveals the top card of their library. If it's an artifact, creature, enchantment, or land card, the player may put it onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GATE_TO_THE_AETHER, "Gate to the Aether", "{6}")
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::performed_by(PlayerRef::Triggering, Effect::seq(vec![
    Effect::Reveal(Objects::TopOfLibrary { of: PlayerRef::Triggering, count: Box::new(Amount::Fixed(1)) }).named("revealed"),
    Effect::when(Condition::Matches { what: Objects::named("revealed"), filter: ObjectFilter::in_zone(FilterZone::Any).any_type(&[CardType::Artifact, CardType::Creature, CardType::Enchantment, CardType::Land]) },
        Effect::Optional { effect: Box::new(Effect::PutOntoBattlefield { what: Objects::named("revealed"), owner_controls: false, under: Some(PlayerRef::Triggering), attached_to: None, tapped: false, counters: vec![] }) }),
]))).with_text("At the beginning of each player's upkeep, that player reveals the top card of their library. If it's an artifact, creature, enchantment, or land card, the player may put it onto the battlefield."))
}
