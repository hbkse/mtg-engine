use crate::helpers::*;
use crate::ids::MISERYS_SHADOW;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Misery's Shadow: If a creature an opponent controls would die, exile it instead.
// {1}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISERYS_SHADOW,
        "Misery's Shadow",
        "{1}{B}",
        &["Shade"],
        2,
        2,
    )
    // Rules 614.1a / 700.4: dying is going from the battlefield to a graveyard.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: opponents_creature(),
        },
        instead: Instead::Exile,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            mtg_engine_core::effect::Effect::pump_self(1, 1),
        )
        .with_text("{1}: This creature gets +1/+1 until end of turn."),
    )
}
