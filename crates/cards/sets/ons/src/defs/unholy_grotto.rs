use crate::helpers::*;
use crate::ids::UNHOLY_GROTTO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Unholy Grotto: {T}: Add {C}.
// {B}, {T}: Put target Zombie card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::land(UNHOLY_GROTTO, "Unholy Grotto")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{B}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .subtype("Zombie"),
                )],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                },
            )
            .with_text(
                "{B}, {T}: Put target Zombie card from your graveyard on top of your library.",
            ),
        )
}
