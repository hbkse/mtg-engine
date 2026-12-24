use crate::ids::EXPLOSIVE_REVELATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Explosive Revelation: Choose any target. Reveal cards from the top of your library until you reveal a nonland card. Explosive Revelation deals damage equal to that card's mana value to that permanent or player. Put the nonland card into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPLOSIVE_REVELATION, "Explosive Revelation", "{3}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            // The nonland card goes to your hand ("revealed"); the lands
            // revealed before it stay where they are, tracked.
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                count: None,
                choose: None,
            }
            .named("revealed"),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::named("revealed"),
                    what: Quantity::ManaValue,
                },
            },
            Effect::PutIntoLibrary {
                what: Objects::named("all revealed"),
                position: LibraryPosition::BottomInAnyOrder,
            },
        ]),
    )
}
