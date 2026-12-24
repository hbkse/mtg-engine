use crate::helpers::*;
use crate::ids::SKIRSDAG_CULTIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skirsdag Cultist: {R}, {T}, Sacrifice a creature: This creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRSDAG_CULTIST,
        "Skirsdag Cultist",
        "{2}{R}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{R}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature()),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{R}, {T}, Sacrifice a creature: This creature deals 2 damage to any target."),
    )
}
