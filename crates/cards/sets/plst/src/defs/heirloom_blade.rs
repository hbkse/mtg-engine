use crate::helpers::*;
use crate::ids::HEIRLOOM_BLADE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, Predicate, SharedQuality};

// Heirloom Blade: Equipped creature gets +3/+1.
// Whenever equipped creature dies, you may reveal cards from the top of your library until you reveal a creature card that shares a creature type with it. Put that card into your hand and the rest on the bottom of your library in a random order.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HEIRLOOM_BLADE, "Heirloom Blade", "{3}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 1))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::RevealUntil {
                        player: PlayerRef::Controller,
                        // Rule 608.2h: as the creature last existed.
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .shares(
                                SharedQuality::CreatureType,
                                ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                            ),
                        destination: CardDestination::Hand,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        count: None,
                        choose: None,
                    }),
                },
            )
            .with_text("Whenever equipped creature dies, you may reveal cards from the top of your library until you reveal a creature card that shares a creature type with it. Put that card into your hand and the rest on the bottom of your library in a random order."),
        )
}
