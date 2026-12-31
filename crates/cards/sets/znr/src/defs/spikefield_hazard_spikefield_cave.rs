use crate::ids::SPIKEFIELD_HAZARD_SPIKEFIELD_CAVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Spikefield Hazard: Spikefield Hazard deals 1 damage to any target. If a permanent dealt damage this way would die this turn, exile it instead.
// // Spikefield Cave: This land enters tapped.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        SPIKEFIELD_HAZARD_SPIKEFIELD_CAVE,
        "Spikefield Hazard",
        "{R}",
    )
    .spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(1, 0).named("damaged"),
            Effect::exile_instead_of_dying(Objects::named("damaged")),
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(SPIKEFIELD_HAZARD_SPIKEFIELD_CAVE, "Spikefield Cave")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana(ManaType::Red)),
    )
}
