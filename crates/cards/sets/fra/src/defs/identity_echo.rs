use crate::helpers::*;
use crate::ids::IDENTITY_ECHO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Identity Echo: {3}{R}: Exile target creature or planeswalker you control. Reveal cards from the top of your library until you reveal a creature or planeswalker card. Put that card onto the battlefield and the rest on the bottom of your library in a random order. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IDENTITY_ECHO, "Identity Echo", "{2}{R}").with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}{R}")],
            vec![TargetSpec::creature_or_planeswalker().you_control()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                },
            ]),
        )
        .with_text("{3}{R}: Exile target creature or planeswalker you control. Reveal cards from the top of your library until you reveal a creature or planeswalker card. Put that card onto the battlefield and the rest on the bottom of your library in a random order. Activate only as a sorcery."),
    )
}
