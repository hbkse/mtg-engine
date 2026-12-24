use crate::helpers::*;
use crate::ids::ILLUSORY_GAINS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Illusory Gains: Enchant creature
// You control enchanted creature.
// Whenever a creature an opponent controls enters, attach this Aura to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ILLUSORY_GAINS,
        "Illusory Gains",
        "{3}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(
        Ability::triggered(
            Trigger::enters(opponents_creature()),
            vec![],
            Effect::Attach {
                what: Objects::This,
                to: Objects::Triggering,
            },
        )
        .with_text(
            "Whenever a creature an opponent controls enters, attach this Aura to that creature.",
        ),
    )
}
