use crate::ids::INVENTORS_AXE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inventor's Axe: Flash
// When this Equipment enters, you get {E}{E} (two energy counters).
// When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +2/+0.
// Equip—Pay {E}{E}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INVENTORS_AXE, "Inventor's Axe", "{R}")
        .with_subtypes(&["Equipment"])
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
                .with_text("When this Equipment enters, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::equip_with(
            vec![Cost::PayEnergy(2)],
            "Pay {E}{E}",
            false,
        ))
}
