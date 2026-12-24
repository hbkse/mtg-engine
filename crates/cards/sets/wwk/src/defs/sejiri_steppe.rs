use crate::ids::SEJIRI_STEPPE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Sejiri Steppe: This land enters tapped.
// When this land enters, target creature you control gains protection from the color of your choice until end of turn.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SEJIRI_STEPPE, "Sejiri Steppe")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::ChooseColor,
                    Effect::gain_ability(
                        Objects::Target(0),
                        Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                    ),
                ]),
            )
            .with_text("When this land enters, target creature you control gains protection from the color of your choice until end of turn."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::White))
}
