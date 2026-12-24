use crate::helpers::*;
use crate::ids::HALL_OF_HELIODS_GENEROSITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Hall of Heliod's Generosity: {T}: Add {C}.
// {1}{W}, {T}: Put target enchantment card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::land(HALL_OF_HELIODS_GENEROSITY, "Hall of Heliod's Generosity")
    .legendary()
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().with_type(CardType::Enchantment),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
        .with_text("{1}{W}, {T}: Put target enchantment card from your graveyard on top of your library."),
    )
}
