use crate::ids::LEAD_GOLEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Lead Golem: Whenever this creature attacks, it doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEAD_GOLEM, "Lead Golem", "{5}", &["Golem"], 3, 5)
        .also_type(CardType::Artifact)
        .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::doesnt_untap_during_next_untap_step(Objects::This, None),
        )
        .with_text("Whenever this creature attacks, it doesn't untap during its controller's next untap step."),
    )
}
