use crate::helpers::*;
use crate::ids::SWORD_OF_SINEW_AND_STEEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Sword of Sinew and Steel: Equipped creature gets +2/+2 and has protection from black and from red.
// Whenever equipped creature deals combat damage to a player, destroy up to one target planeswalker and up to one target artifact.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SWORD_OF_SINEW_AND_STEEL, "Sword of Sinew and Steel", "{3}", "{2}")
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(have(ObjectFilter::attached(), protection_from(Color::Black)))
    .with_ability(have(ObjectFilter::attached(), protection_from(Color::Red)))
    .with_ability(
        Ability::triggered(
            equipped_hits_player(),
            vec![
                TargetSpec::object(planeswalker()).optional(),
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .optional()
                    .separate_word(),
            ],
            Effect::Destroy(Objects::EachTarget),
        )
        .with_text("Whenever equipped creature deals combat damage to a player, destroy up to one target planeswalker and up to one target artifact."),
    )
}
