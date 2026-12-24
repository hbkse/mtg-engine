use crate::helpers::*;
use crate::ids::ARCBOUND_RAVAGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Arcbound Ravager: Sacrifice an artifact: Put a +1/+1 counter on this creature.
// Modular 1 (This creature enters with a +1/+1 counter on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCBOUND_RAVAGER,
        "Arcbound Ravager",
        "{2}",
        &["Beast"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("Sacrifice an artifact: Put a +1/+1 counter on this creature."),
    )
    .modular(1)
}
