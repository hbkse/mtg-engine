use crate::helpers::*;
use crate::ids::BLACKBLOOM_ROGUE_BLACKBLOOM_BOG;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Blackbloom Rogue: Menace (This creature can't be blocked except by two or more creatures.)
// This creature gets +3/+0 as long as an opponent has eight or more cards in their graveyard.
// // Blackbloom Bog: This land enters tapped.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACKBLOOM_ROGUE_BLACKBLOOM_BOG,
        "Blackbloom Rogue",
        "{2}{B}",
        &["Human", "Rogue"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(self_static(
        opponent_has_eight_in_graveyard(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_modal_back_face(
        CardDefinition::land(BLACKBLOOM_ROGUE_BLACKBLOOM_BOG, "Blackbloom Bog")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana(ManaType::Black)),
    )
}
