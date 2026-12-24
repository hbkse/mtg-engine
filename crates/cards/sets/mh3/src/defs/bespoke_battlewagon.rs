use crate::helpers::*;
use crate::ids::BESPOKE_BATTLEWAGON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Bespoke Battlewagon: {T}: You get {E}{E} (two energy counters).
// {T}, Pay {E}{E}: Tap target creature.
// {T}, Pay {E}{E}{E}: Draw a card.
// Pay {E}{E}{E}{E}: This Vehicle becomes an artifact creature until end of turn.
// Crew 4
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BESPOKE_BATTLEWAGON, "Bespoke Battlewagon", "{3}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 6)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::energy(PlayerRef::Controller, 2),
            )
            .with_text("{T}: You get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::PayEnergy(2)],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{T}, Pay {E}{E}: Tap target creature."),
        )
        .with_ability(
            Ability::activated(vec![Cost::Tap, Cost::PayEnergy(3)], vec![], Effect::draw(1))
                .with_text("{T}, Pay {E}{E}{E}: Draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(4)],
                vec![],
                becomes_artifact_creature(Objects::This, true),
            )
            .with_text(
                "Pay {E}{E}{E}{E}: This Vehicle becomes an artifact creature until end of turn.",
            ),
        )
        .with_ability(Ability::crew(4))
}
