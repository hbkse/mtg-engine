use crate::ids::GLASSWING_GRACE_AGE_GRACED_CHAPEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Glasswing Grace: Enchant creature
// Enchanted creature gets +2/+2 and has flying and lifelink.
// // Age-Graced Chapel: This land enters tapped.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GLASSWING_GRACE_AGE_GRACED_CHAPEL,
        "Glasswing Grace",
        "{3}{W/B}{W/B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
    .with_modal_back_face(
        CardDefinition::land(GLASSWING_GRACE_AGE_GRACED_CHAPEL, "Age-Graced Chapel")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana_of_choice(&[
                ManaType::White,
                ManaType::Black,
            ])),
    )
}
