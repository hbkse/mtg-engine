use crate::ids::SOARING_SEACLIFF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Soaring Seacliff: This land enters tapped.
// When this land enters, target creature gains flying until end of turn.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SOARING_SEACLIFF, "Soaring Seacliff")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            )
            .with_text("When this land enters, target creature gains flying until end of turn."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
}
