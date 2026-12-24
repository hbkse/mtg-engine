use crate::helpers::*;
use crate::ids::INHERITED_ENVELOPE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;

// Inherited Envelope: When this artifact enters, the Ring tempts you.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INHERITED_ENVELOPE, "Inherited Envelope", "{3}")
        .with_ability(
            Ability::when_enters(Effect::ring_tempts_you())
                .with_text("When this artifact enters, the Ring tempts you."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
