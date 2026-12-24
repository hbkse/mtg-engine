use crate::ids::CRYSTAL_GOLEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Crystal Golem: At the beginning of your end step, this creature phases out. (While it's phased out, it's treated as though it doesn't exist. It phases in before you untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYSTAL_GOLEM, "Crystal Golem", "{4}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::phase_out(Objects::This),
            )
            .with_text("At the beginning of your end step, this creature phases out."),
        )
}
