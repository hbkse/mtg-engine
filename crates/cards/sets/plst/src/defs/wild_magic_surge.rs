use crate::helpers::*;
use crate::ids::WILD_MAGIC_SURGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wild Magic Surge: Destroy target permanent an opponent controls. Its controller reveals cards from the top of their library until they reveal a permanent card that shares a card type with that permanent. They put that card onto the battlefield and the rest on the bottom of their library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILD_MAGIC_SURGE, "Wild Magic Surge", "{R}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().opponent_controls(),
        )],
        Effect::seq(vec![
            Effect::call("that permanent", Objects::Target(0)),
            Effect::Destroy(Objects::Target(0)),
            Effect::RevealUntil {
                player: PlayerRef::ControllerOfTarget(0),
                // Rule 608.2h: its card types as it last existed, or its
                // own now if it wasn't destroyed.
                filter: permanent_card(FilterZone::Library).shares(
                    SharedQuality::CardType,
                    ObjectFilter::permanent().among(Objects::named("that permanent")),
                ),
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            },
        ]),
    )
}
