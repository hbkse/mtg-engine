use crate::helpers::*;
use crate::ids::PIRANHA_MARSH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Piranha Marsh: This land enters tapped.
// When this land enters, target player loses 1 life.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(PIRANHA_MARSH, "Piranha Marsh")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                lose(1, PlayerRef::Target(0)),
            )
            .with_text("When this land enters, target player loses 1 life."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Black))
}
