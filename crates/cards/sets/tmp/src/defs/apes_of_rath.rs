use crate::ids::APES_OF_RATH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Apes of Rath: Whenever this creature attacks, it doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(APES_OF_RATH, "Apes of Rath", "{2}{G}{G}", &["Ape"], 5, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::doesnt_untap_during_next_untap_step(Objects::This, None),
            )
            .with_text("Whenever this creature attacks, it doesn't untap during its controller's next untap step."),
        )
}
