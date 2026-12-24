use crate::helpers::*;
use crate::ids::SASH_AND_WAISTCOAT_UNMEN;
use mtg_engine_core::ability::{Ability, Activator, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Sash and Waistcoat, Unmen: Whenever a face-down creature attacks one of your opponents, it can't be blocked this combat.
// {3}: Manifest the top card of your library. Any player may activate this ability but only as a sorcery. (To manifest a card, put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SASH_AND_WAISTCOAT_UNMEN,
        "Sash and Waistcoat, Unmen",
        "{1}{U}",
        &["Insect", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attacks(
                ObjectFilter::creature()
                    .face_down(true)
                    .attacking_player(ControllerFilter::Opponent),
            ),
            vec![],
            Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                Objects::Triggering,
                Restriction::CantBeBlocked,
            ))),
        )
        .with_text("Whenever a face-down creature attacks one of your opponents, it can't be blocked this combat."),
    )
    .with_ability(
        // Rules 602.1b, 602.5d: "your library" is that of whoever activates it.
        Ability::activated_sorcery(vec![mana("{3}")], vec![], Effect::manifest_top(1))
            .activated_by(Activator::AnyPlayer)
            .with_text("{3}: Manifest the top card of your library. Any player may activate this ability but only as a sorcery."),
    )
}
