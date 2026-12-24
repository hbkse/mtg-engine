use crate::ids::SEJIRI_SHELTER_SEJIRI_GLACIER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sejiri Shelter: Target creature you control gains protection from the color of your choice until end of turn.
// // Sejiri Glacier: This land enters tapped.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEJIRI_SHELTER_SEJIRI_GLACIER, "Sejiri Shelter", "{1}{W}")
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::ChooseColor,
                // Rules 608.2d / 611.2c: the chosen color is fixed into the
                // granted protection (702.16a).
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ]),
        )
        .with_modal_back_face(
            CardDefinition::land(SEJIRI_SHELTER_SEJIRI_GLACIER, "Sejiri Glacier")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::White)),
        )
}
