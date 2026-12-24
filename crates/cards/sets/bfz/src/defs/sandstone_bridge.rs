use crate::ids::SANDSTONE_BRIDGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::White;
use mtg_engine_core::target::TargetSpec;

// Sandstone Bridge: This land enters tapped.
// When this land enters, target creature gets +1/+1 and gains vigilance until end of turn.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SANDSTONE_BRIDGE, "Sandstone Bridge")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::pump(0, 1, 1),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                ]),
            )
            .with_text("When this land enters, target creature gets +1/+1 and gains vigilance until end of turn."),
        )
        .with_ability(Ability::tap_for_mana(White))
}
