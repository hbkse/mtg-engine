use crate::ids::CRACKDOWN_CONSTRUCT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Crackdown Construct: Whenever you activate an ability of an artifact or creature that isn't a mana ability, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRACKDOWN_CONSTRUCT, "Crackdown Construct", "{4}", &["Construct"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            // Rule 602.2a: activating an ability; mana abilities (605)
            // record no activation event.
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .source(ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature])),
                ),
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("Whenever you activate an ability of an artifact or creature that isn't a mana ability, this creature gets +1/+1 until end of turn."),
        )
}
